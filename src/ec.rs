//! Доступ к EC ноутбука через WMI (root\wmi, класс MSI_ACPI) − без сторонних драйверов.
//!
//! Прошивка предоставляет высокоуровневый WMI-интерфейс `SWbemObject`:
//!   Get_EC  -> Data.Bytes[2..] = строка версии прошивки EC
//!   Get_Data(Data = Package_32 { Bytes[0] = адрес }) -> Data.Bytes[1] = значение
//!   Set_Data(Data = Package_32 { Bytes[0] = адрес, Bytes[1] = значение })
//! Для подсветки MS-17L2: адрес 0xD3, значение = 0x80 | уровень (0..3).

use windows::core::{BSTR, Interface};
use windows::Win32::System::Com::*;
use windows::Win32::System::Ole::*;
use windows::Win32::System::Variant::*;
use windows::Win32::System::Wmi::*;

pub const EC_KBD: u8 = 0xD3;
pub const EC_BASE: u8 = 0x80;
pub const LEVEL_NAMES: [&str; 4] = ["Выкл", "Низкий", "Средний", "Максимум"];

pub type EcResult<T> = Result<T, String>;

fn bstr(s: &str) -> BSTR {
    BSTR::from(s)
}

/// Достаёт байты из VARIANT (массив байт или массив VARIANT с байтами) и освобождает его.
unsafe fn variant_to_bytes(var: &mut VARIANT) -> EcResult<Vec<u8>> {
    let vt = var.Anonymous.Anonymous.vt.0 as u32;
    let vt_ui1_array = VT_ARRAY.0 as u32 | VT_UI1.0 as u32;
    let vt_var_array = VT_ARRAY.0 as u32 | VT_VARIANT.0 as u32;
    let mut out = Vec::new();
    if vt == vt_ui1_array {
        let count = VariantGetElementCount(var) as usize;
        out.resize(count, 0u8);
        if let Err(e) = VariantToBuffer(var, out.as_mut_ptr() as *mut core::ffi::c_void, count as u32) {
            let _ = VariantClear(var);
            return Err(format!("VariantToBuffer: {e}"));
        }
    } else if vt == vt_var_array {
        let parray = var.Anonymous.Anonymous.Anonymous.parray;
        let count = VariantGetElementCount(var) as usize;
        let mut pdata: *mut core::ffi::c_void = std::ptr::null_mut();
        if let Err(e) = SafeArrayAccessData(parray, &mut pdata) {
            let _ = VariantClear(var);
            return Err(format!("SafeArrayAccessData: {e}"));
        }
        let elems = std::slice::from_raw_parts(pdata as *const VARIANT, count);
        let mut err = None;
        for (i, e) in elems.iter().enumerate() {
            let et = e.Anonymous.Anonymous.vt.0 as u32;
            let b = match et {
                x if x == VT_UI1.0 as u32 => e.Anonymous.Anonymous.Anonymous.bVal,
                x if x == VT_I4.0 as u32 || x == VT_UI4.0 as u32 => e.Anonymous.Anonymous.Anonymous.lVal as u8,
                other => {
                    err = Some(format!("элемент {i}: неожиданный тип 0x{other:04x}"));
                    break;
                }
            };
            out.push(b);
        }
        let _ = SafeArrayUnaccessData(parray);
        if let Some(e) = err {
            let _ = VariantClear(var);
            return Err(e);
        }
    } else {
        let _ = VariantClear(var);
        return Err(format!("неожиданный тип массива 0x{vt:04x}"));
    }
    let _ = VariantClear(var);
    Ok(out)
}

/// Создаёт VARIANT с массивом вариантов (VT_ARRAY|VT_VARIANT), каждый элемент − VT_UI1.
unsafe fn bytes_to_variant_array(bytes: &[u8]) -> EcResult<VARIANT> {
    let bound = SAFEARRAYBOUND { cElements: bytes.len() as u32, lLbound: 0 };
    let psa = SafeArrayCreate(VT_VARIANT, 1, &bound);
    if psa.is_null() {
        return Err("SafeArrayCreate вернул NULL".into());
    }
    let mut pdata: *mut core::ffi::c_void = std::ptr::null_mut();
    if let Err(e) = SafeArrayAccessData(psa, &mut pdata) {
        return Err(format!("SafeArrayAccessData: {e}"));
    }
    let elems = std::slice::from_raw_parts_mut(pdata as *mut VARIANT, bytes.len());
    for (i, b) in bytes.iter().enumerate() {
        let mut v: VARIANT = std::mem::zeroed();
        (*v.Anonymous.Anonymous).vt = VT_UI1;
        (*v.Anonymous.Anonymous).Anonymous.bVal = *b;
        elems[i] = v;
    }
    let _ = SafeArrayUnaccessData(psa);
    let mut var: VARIANT = std::mem::zeroed();
    (*var.Anonymous.Anonymous).vt = VARENUM(VT_ARRAY.0 | VT_VARIANT.0);
    (*var.Anonymous.Anonymous).Anonymous.parray = psa;
    Ok(var)
}

/// VARIANT с VT_DISPATCH на SWbemObject.
unsafe fn object_to_variant(obj: &ISWbemObject) -> EcResult<VARIANT> {
    let disp: IDispatch = obj.cast::<IDispatch>().map_err(|e| format!("ISWbemObject -> IDispatch: {e}"))?;
    let mut var: VARIANT = std::mem::zeroed();
    (*var.Anonymous.Anonymous).vt = VT_DISPATCH;
    (*var.Anonymous.Anonymous).Anonymous.pdispVal = std::mem::ManuallyDrop::new(Some(disp));
    Ok(var)
}

/// Достаёт вложенный SWbemObject из VARIANT (VT_DISPATCH / VT_UNKNOWN) и освобождает VARIANT.
unsafe fn extract_object(var: &mut VARIANT) -> EcResult<ISWbemObject> {
    let vt = var.Anonymous.Anonymous.vt.0 as u32;
    let res = {
        let inner = &var.Anonymous.Anonymous.Anonymous;
        match vt {
            9 => {
                let disp: Option<IDispatch> = (*inner.pdispVal).clone();
                match disp {
                    Some(d) => d.cast::<ISWbemObject>().map_err(|e| format!("IDispatch -> ISWbemObject: {e}")),
                    None => Err("pdispVal = NULL".to_string()),
                }
            }
            13 => {
                let unk: Option<windows::core::IUnknown> = (*inner.punkVal).clone();
                match unk {
                    Some(u) => u.cast::<ISWbemObject>().map_err(|e| format!("IUnknown -> ISWbemObject: {e}")),
                    None => Err("punkVal = NULL".to_string()),
                }
            }
            _ => Err(format!("неожиданный тип объекта 0x{vt:04x}")),
        }
    };
    let _ = VariantClear(var);
    res
}

unsafe fn prop_value(obj: &ISWbemObject, name: &str) -> EcResult<VARIANT> {
    obj.Properties_()
        .map_err(|e| format!("Properties_: {e}"))?
        .Item(&bstr(name), 0)
        .map_err(|e| format!("свойство {name}: {e}"))?
        .Value()
        .map_err(|e| format!("значение {name}: {e}"))
}

unsafe fn prop_set_value(obj: &ISWbemObject, name: &str, var: &VARIANT) -> EcResult<()> {
    obj.Properties_()
        .map_err(|e| format!("Properties_: {e}"))?
        .Item(&bstr(name), 0)
        .map_err(|e| format!("свойство {name}: {e}"))?
        .SetValue(var as *const VARIANT)
        .map_err(|e| format!("запись {name}: {e}"))
}

/// Обёртка над MSI_ACPI. Создаётся и используется только в одном потоке (COM STA).
pub struct WmiEc {
    _locator: ISWbemLocator,
    _services: ISWbemServices,
    inst: ISWbemObject,
    pkg_cls: ISWbemObject,
    pub firmware: String,
}

impl WmiEc {
    pub fn connect() -> EcResult<Self> {
        unsafe {
            // S_OK / S_FALSE / RPC_E_CHANGED_MODE − всё нормально, COM уже может быть инициализирован
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);

            let locator: ISWbemLocator =
                CoCreateInstance(&SWbemLocator, None, CLSCTX_INPROC_SERVER).map_err(|e| format!("CoCreateInstance: {e}"))?;
            let services = locator
                .ConnectServer(
                    &bstr("."),
                    &bstr("ROOT\\WMI"),
                    &BSTR::new(),
                    &BSTR::new(),
                    &BSTR::new(),
                    &BSTR::new(),
                    0,
                    None,
                )
                .map_err(|e| format!("ConnectServer: {e}"))?;
            let set = services
                .ExecQuery(&bstr("SELECT * FROM MSI_ACPI"), &bstr("WQL"), 0, None)
                .map_err(|e| format!("ExecQuery MSI_ACPI: {e}"))?;
            let count = set.Count().map_err(|e| format!("MSI_ACPI.Count: {e}"))?;
            if count <= 0 {
                return Err("экземпляр MSI_ACPI не найден".into());
            }
            let inst = set.ItemIndex(0).map_err(|e| format!("MSI_ACPI.ItemIndex: {e}"))?;
            let pkg_cls = services
                .Get(&bstr("Package_32"), 0, None)
                .map_err(|e| format!("Get Package_32: {e}"))?;

            // версия прошивки EC через Get_EC
            let out = inst
                .ExecMethod_(&bstr("Get_EC"), None::<&IDispatch>, 0, None)
                .map_err(|e| format!("Get_EC: {e}"))?;
            let mut v = prop_value(&out, "Data")?;
            let data_obj = extract_object(&mut v)?;
            let mut vb = prop_value(&data_obj, "Bytes")?;
            let ec = variant_to_bytes(&mut vb)?;
            let firmware: String = ec
                .iter()
                .skip(2)
                .take_while(|c| (0x20..0x7f).contains(*c))
                .map(|c| *c as char)
                .collect();

            Ok(Self { _locator: locator, _services: services, inst, pkg_cls, firmware })
        }
    }

    /// Пакет данных 32 байта: Get_Data / Set_Data (Data = Package_32).
    unsafe fn call_data(&self, method: &str, data: Vec<u8>) -> EcResult<Option<Vec<u8>>> {
        let is_set = method == "Set_Data";
        let pkg = self.pkg_cls.SpawnInstance_(0).map_err(|e| format!("Package_32.SpawnInstance_: {e}"))?;
        let mut vbytes = bytes_to_variant_array(&data)?;
        prop_set_value(&pkg, "Bytes", &vbytes)?;
        let _ = VariantClear(&mut vbytes);

        let m = self
            .inst
            .Methods_()
            .map_err(|e| format!("Methods_: {e}"))?
            .Item(&bstr(method), 0)
            .map_err(|e| format!("метод {method}: {e}"))?;
        let inp_cls = m.InParameters().map_err(|e| format!("InParameters {method}: {e}"))?;
        let inp = inp_cls.SpawnInstance_(0).map_err(|e| format!("SpawnInstance_ in-params: {e}"))?;
        let mut vobj = object_to_variant(&pkg)?;
        prop_set_value(&inp, "Data", &vobj)?;
        let _ = VariantClear(&mut vobj);

        let out = self
            .inst
            .ExecMethod_(&bstr(method), &*inp, 0, None)
            .map_err(|e| format!("{method}: {e}"))?;
        if is_set {
            return Ok(None);
        }
        let mut v = prop_value(&out, "Data")?;
        let data_obj = extract_object(&mut v)?;
        let mut vb = prop_value(&data_obj, "Bytes")?;
        Ok(Some(variant_to_bytes(&mut vb)?))
    }

    pub fn read_byte(&self, addr: u8) -> EcResult<u8> {
        let mut data = vec![0u8; 32];
        data[0] = addr;
        unsafe {
            let bytes = self.call_data("Get_Data", data)?.ok_or_else(|| "Get_Data не вернул Data".to_string())?;
            if bytes.len() < 2 {
                return Err(format!("Get_Data вернул {} байт", bytes.len()));
            }
            Ok(bytes[1])
        }
    }

    pub fn write_byte(&self, addr: u8, val: u8) -> EcResult<()> {
        let mut data = vec![0u8; 32];
        data[0] = addr;
        data[1] = val;
        unsafe {
            self.call_data("Set_Data", data)?;
            Ok(())
        }
    }

    /// Текущий уровень подсветки 0..3 (младшие 2 бита регистра 0xD3).
    pub fn get_level(&self) -> EcResult<u8> {
        Ok(self.read_byte(EC_KBD)? & 0x03)
    }

    /// Установить уровень 0..3: в регистр пишется 0x80 | уровень.
    pub fn set_level(&self, level: u8) -> EcResult<()> {
        self.write_byte(EC_KBD, EC_BASE | (level & 0x03))
    }
}

