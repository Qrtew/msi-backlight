//! Automatic detection of the laptop model and BIOS version from firmware data (Windows registry).
//!
//! The `HKLM\HARDWARE\DESCRIPTION\System\BIOS` key is filled by the BIOS/UEFI itself:
//!   SystemManufacturer / SystemProductName: manufacturer and model;
//!   BaseBoardManufacturer / BaseBoardProduct: board (e.g. MS-17L2);
//!   BIOSVersion: BIOS version.

use windows::core::PCWSTR;
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};

#[derive(Clone, Debug, Default)]
pub struct MachineInfo {
    pub manufacturer: String,
    pub product: String,
    pub board: String,
    pub bios: String,
}

fn reg_sz(name: &str) -> Option<String> {
    let key = windows::core::w!("HARDWARE\\DESCRIPTION\\System\\BIOS");
    let value: Vec<u16> = name.encode_utf16().chain(std::iter::once(0)).collect();
    unsafe {
        let mut size: u32 = 0;
        let r = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key,
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            None,
            Some(&mut size),
        );
        if r != ERROR_SUCCESS || size == 0 {
            return None;
        }
        let mut buf = vec![0u16; (size as usize + 1) / 2 + 1];
        let mut size2 = (buf.len() * 2) as u32;
        let r = RegGetValueW(
            HKEY_LOCAL_MACHINE,
            key,
            PCWSTR(value.as_ptr()),
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr() as *mut core::ffi::c_void),
            Some(&mut size2),
        );
        if r != ERROR_SUCCESS {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        let text = String::from_utf16_lossy(&buf[..len]).trim().to_string();
        if text.is_empty() {
            None
        } else {
            Some(text)
        }
    }
}

impl MachineInfo {
    pub fn detect() -> Self {
        Self {
            manufacturer: reg_sz("SystemManufacturer").unwrap_or_default(),
            product: reg_sz("SystemProductName").unwrap_or_default(),
            board: reg_sz("BaseBoardProduct").unwrap_or_default(),
            bios: reg_sz("BIOSVersion").unwrap_or_default(),
        }
    }

    fn msi_name(raw: &str) -> Option<&'static str> {
        let l = raw.to_ascii_lowercase();
        if l.contains("micro-star") || l.contains("msi") {
            Some("MSI")
        } else {
            None
        }
    }

    /// Whether anything could be detected.
    pub fn detected(&self) -> bool {
        !self.product.is_empty() || !self.board.is_empty()
    }

    /// Short manufacturer name: "Micro-Star International Co., Ltd." -> "MSI".
    pub fn brand(&self) -> String {
        Self::msi_name(&self.manufacturer)
            .map(|s| s.to_string())
            .unwrap_or_else(|| self.manufacturer.clone())
    }

    /// Model verified with this program: Katana GF76 11UC (board MS-17L2).
    pub fn is_tested_model(&self) -> bool {
        self.board.eq_ignore_ascii_case("MS-17L2")
    }

    /// Line under the title: manufacturer, model, board, BIOS and EC register.
    pub fn subtitle(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        let brand = self.brand();
        match (brand.is_empty(), self.product.is_empty()) {
            (false, false) => parts.push(format!("{brand} {}", self.product)),
            (true, false) => parts.push(self.product.clone()),
            (false, true) => parts.push(brand),
            (true, true) => {}
        }
        if !self.board.is_empty() {
            parts.push(self.board.clone());
        }
        if !self.bios.is_empty() {
            parts.push(format!("BIOS {}", self.bios));
        }
        parts.push("EC 0xD3".to_string());
        parts.join(" · ")
    }
}
