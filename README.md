# MSI Backlight

**English** | [Русский](#русский) | [中文](#中文)

**Backlight driver for single-color (single-zone) MSI laptop keyboards: 4 brightness levels and animations without MSI Center or third-party drivers.**

Windows · Rust · egui

**Download:** [MSI.Backlight.exe (latest release)](https://github.com/Qrtew/msi-backlight/releases/latest)

---

## What is it

A small utility for MSI laptops with single-color (for example, red) keyboard backlight. It talks directly to the embedded controller (EC) through the vendor WMI interface `MSI_ACPI`, so it does not need MSI Center, Dragon Center, vendor services or drivers.

Tested on **MSI Katana GF76 11UC (board MS-17L2)**. The model, board and BIOS version are detected automatically on any MSI laptop; nothing is hard-coded for a specific model. Other MSI models with single-zone backlight and the `MSI_ACPI` class may work too (see [Supported models](#supported-models)).

## Features

- **Brightness**: 4 levels: `0 · Off`, `1 · Low`, `2 · Medium`, `3 · Maximum`.
- **Backlight effects**:
  - **Static**: stays at the selected brightness level;
  - **Breathing**: smooth fade out and glow up;
  - **Pulse**: double pulse, like a heartbeat;
  - **Strobe**: fast flashing between maximum and off;
  - **Candle**: random lively flicker;
  - **Ramp**: running brightness wave `3→2→1→0→1→2`;
  - **Key reaction**: flash `3→2→1` on any key press.
- **Speed**: slider `×0.4…×3.0` for animations.
- **Virtual keyboard**: highlights pressed keys and shows the last pressed key. The global low-level hook `WH_KEYBOARD_LL` works even when the app window is not focused.
- **Hardware auto-detection**: model, board and BIOS version come from the UEFI data (Windows registry); the EC firmware version comes from the controller itself. Nothing is hard-coded for a specific model.
- **Three UI languages**: English by default, with Russian and Chinese switches in the top-right corner. The chosen language is remembered for the next launch (`%APPDATA%\MSI Backlight\lang.txt`).
- **Safe exit**: closing the window restores the brightness level that was active before launch.
- **Single instance**: a second launch does not open a competing window.
- **Self-contained `.exe`**: no Python, .NET, Visual C++ Redistributable or other dependencies.

## Run

Double-click **`MSI Backlight.exe`**.

- The app requests administrator rights (UAC) by itself: without them Windows does not allow access to the laptop EC through WMI `MSI_ACPI`.
- Launching a second instance shows "MSI Backlight is already running".
- Closing the window restores the original brightness level. It is shown at the bottom of the window, e.g. `Closing the window restores the original brightness level (3 · Maximum).`
- The backlight on these models is single-zone: it always lights the whole keyboard; the hardware cannot light a single key. The virtual keyboard only visualizes key presses.

## Supported models

| Model | Board | Status |
|---|---|---|
| MSI Katana GF76 11UC | MS-17L2 | ✅ Tested |
| Other MSI laptops with single-zone backlight and `MSI_ACPI` | n/a | ⚠️ May work, untested |

Brightness is controlled by EC register `0xD3` (`0x80 | level`). On other MSI models this address may differ; in that case the app will connect, but brightness may not change or may change incorrectly. If the board is not `MS-17L2`, a yellow "untested model" tag appears under the title.

## How it works

- **EC access** through WMI `root\wmi`, class `MSI_ACPI`:
  - `Get_EC` → EC firmware version;
  - `Get_Data` / `Set_Data` → read and write EC bytes (`Package_32` object).
- **Brightness**: EC register `0xD3`, value `0x80 | level` (low 2 bits: level `0…3`, `0x80`: enable bit).
- **Threads**: UI (egui) ↔ effects engine (writes to EC and restores the original level on exit); a separate thread runs the keyboard hook with its own message loop.
- **Keyboard hook**: winit (egui window) registers keyboard raw input by default, and then Windows stops calling `WH_KEYBOARD_LL` while the app window is in the foreground. So after the window is created, keyboard raw input registration is removed (`RIDEV_REMOVE`); normal key messages still arrive in the window as before, and the hook works again both in its own and in other windows.
- **EC speed**: about 4–6 ms per operation via WMI, so animations run smoothly without noticeable delays.

## Build from source

Requires Rust (stable, `x86_64-pc-windows-msvc`). In the project folder:

```powershell
cargo build --release
```

The binary appears at `target\release\msi-backlight.exe`; rename it to `MSI Backlight.exe` if you like.

Dependencies: `eframe 0.29.1` (egui + glow, minimal features), `windows 0.62.2` (COM/WMI, hooks, Win32). Exact versions are pinned in `Cargo.lock`.

## Command line (diagnostics)

| Command | What it does |
|---|---|
| `MSI Backlight.exe --selftest` | Tests reading/writing all 4 levels and restores the original one. |
| `MSI Backlight.exe --status` | Prints the EC firmware version and the current level. |
| `MSI Backlight.exe --smoke <sec> --log <file>` | Opens the window, writes the summary to a file after N seconds and exits. |
| `--log <file>` | Writes diagnostic output to a file (release build has no console; useful with `--selftest`, `--status`, `--smoke`). |

## Project files

- `src\main.rs`: entry point, administrator elevation, single-instance guard, command-line modes.
- `src\ec.rs`: EC access via WMI `MSI_ACPI`.
- `src\engine.rs`: brightness and effects engine (separate thread).
- `src\hook.rs`: global low-level keyboard hook.
- `src\app.rs`: UI built with egui/eframe.
- `src\i18n.rs`: UI strings (English/Russian/Chinese).
- `src\keyboard.rs`: virtual keyboard layout.
- `src\sysinfo.rs`: automatic detection of model, board and BIOS version.
- `Cargo.toml`, `Cargo.lock`: project manifest and dependencies.
- `LICENSE`: MIT license.

## Notes

- Tested on Katana GF76 11UC with EC firmware `17L2EMS1.108041020…`.
- Use at your own risk: writing to the EC is a low-level operation, although it uses the vendor's standard WMI interface.
- Building needs no SDKs beyond the Rust MSVC toolchain and Windows SDK (usually installed with Visual Studio Build Tools).

## License

[MIT](LICENSE) © 2026 Qrtew

---

# Русский

**Драйвер подсветки для одноцветных (однозонных) клавиатур ноутбуков MSI: 4 уровня яркости и анимации без MSI Center и сторонних драйверов.**

Windows · Rust · egui

**Скачать:** [MSI.Backlight.exe (последний релиз)](https://github.com/Qrtew/msi-backlight/releases/latest)

## Что это

Небольшая программа для ноутбуков MSI с одноцветной (например, красной) подсветкой клавиатуры. Она напрямую работает со встроенным контроллером (EC) через WMI-интерфейс `MSI_ACPI`, поэтому не требует MSI Center, Dragon Center, фирменных служб и драйверов.

Проверено на **MSI Katana GF76 11UC (плата MS-17L2)**. Модель, плата и версия BIOS определяются автоматически у любого ноутбука MSI: ничего не зашито под конкретную модель. Другие модели MSI с однозонной подсветкой и классом `MSI_ACPI` тоже могут работать (см. «Поддерживаемые модели»).

## Возможности

- **Яркость**: 4 ступени: `0 · Выкл`, `1 · Низкий`, `2 · Средний`, `3 · Максимум`.
- **Эффекты подсветки**:
  - **Статично**: выбранный уровень яркости;
  - **Дыхание**: плавное затухание и разгорание;
  - **Пульс**: двойной импульс, как сердцебиение;
  - **Строб**: быстрое мигание максимум/выкл;
  - **Свеча**: случайное живое мерцание;
  - **Рампа**: бегущая волна яркости `3→2→1→0→1→2`;
  - **Реакция на клавиши**: вспышка `3→2→1` при нажатии любой клавиши.
- **Скорость**: ползунок `×0.4…×3.0` для анимаций.
- **Виртуальная клавиатура**: подсвечивает нажатые клавиши и показывает последнюю нажатую клавишу. Глобальный низкоуровневый хук `WH_KEYBOARD_LL` работает, даже когда окно программы не в фокусе.
- **Автоопределение железа**: модель, плата и версия BIOS читаются из данных UEFI (реестр Windows), версия прошивки EC − с самого контроллера. Ничего не зашито под конкретную модель.
- **Три языка интерфейса**: английский по умолчанию, переключатели на русский и китайский в правом верхнем углу. Выбранный язык запоминается для следующего запуска (`%APPDATA%\MSI Backlight\lang.txt`).
- **Безопасный выход**: при закрытии окна возвращается тот уровень яркости, который был до запуска.
- **Один экземпляр**: второй запуск не создаёт конкурирующее окно.
- **Самодостаточный `.exe`**: не нужны Python, .NET, Visual C++ Redistributable и другие зависимости.

## Запуск

Дважды щёлкните **`MSI Backlight.exe`**.

- Программа сама запросит права администратора (UAC): без них Windows не даёт доступ к EC ноутбука через WMI `MSI_ACPI`.
- При запуске второго экземпляра появится сообщение «MSI Backlight уже запущена».
- При закрытии окна возвращается исходный уровень яркости. Он показан внизу окна, например: `При закрытии окна возвращается исходный уровень яркости (3 · Максимум).`
- Подсветка у таких моделей однозонная: она всегда горит целиком, «зажечь одну кнопку» железо не умеет. Виртуальная клавиатура лишь показывает нажатия.

## Поддерживаемые модели

| Модель | Плата | Статус |
|---|---|---|
| MSI Katana GF76 11UC | MS-17L2 | ✅ Проверено |
| Другие MSI с однозонной подсветкой и `MSI_ACPI` | н/д | ⚠️ Возможно, но не проверено |

Яркость задаётся регистром EC `0xD3` (`0x80 | уровень`). На других моделях MSI этот адрес может отличаться: тогда программа подключится, но яркость может не меняться или меняться неправильно. Если плата не `MS-17L2`, под заголовком появляется жёлтая пометка «untested model» / «модель не из проверенных».

## Как это работает

- **Доступ к EC** через WMI `root\wmi`, класс `MSI_ACPI`:
  - `Get_EC` → версия прошивки EC;
  - `Get_Data` / `Set_Data` → чтение и запись байтов EC (объект `Package_32`).
- **Яркость**: регистр EC `0xD3`, значение `0x80 | уровень` (младшие 2 бита: ступень `0…3`, `0x80`: бит включения).
- **Потоки**: UI (egui) ↔ движок эффектов (пишет в EC и возвращает исходный уровень при выходе); отдельный поток: хук клавиатуры со своим циклом сообщений.
- **Хук клавиатуры**: winit (окно egui) по умолчанию регистрирует raw input клавиатуры, и тогда Windows перестаёт вызывать `WH_KEYBOARD_LL`, пока окно программы на переднем плане. Поэтому после создания окна регистрация raw input клавиатуры снимается (`RIDEV_REMOVE`); обычные сообщения клавиш в окно при этом приходят как раньше, а хук снова работает и в своём окне, и в чужих.
- **Скорость EC**: около 4–6 мс на операцию через WMI, поэтому анимации идут плавно без заметных задержек.

## Сборка из исходников

Нужен установленный Rust (stable, `x86_64-pc-windows-msvc`). В папке с проектом:

```powershell
cargo build --release
```

Готовый файл появится в `target\release\msi-backlight.exe` (можно переименовать в `MSI Backlight.exe`).

Зависимости: `eframe 0.29.1` (egui + glow, без лишних функций), `windows 0.62.2` (COM/WMI, хуки, Win32). Точные версии зафиксированы в `Cargo.lock`.

## Командная строка (диагностика)

| Команда | Что делает |
|---|---|
| `MSI Backlight.exe --selftest` | Проверяет чтение/запись всех 4 уровней и возвращает исходный. |
| `MSI Backlight.exe --status` | Показывает прошивку EC и текущий уровень. |
| `MSI Backlight.exe --smoke <сек> --log <файл>` | Открывает окно, через N секунд записывает итог в файл и закрывается. |
| `--log <файл>` | Писать вывод диагностики в файл (в release-сборке консоли нет; полезно вместе с `--selftest`, `--status`, `--smoke`). |

## Файлы проекта

- `src\main.rs`: точка входа, запрос прав администратора, защита от второго экземпляра, режимы командной строки.
- `src\ec.rs`: доступ к EC через WMI `MSI_ACPI`.
- `src\engine.rs`: движок яркости и эффектов (отдельный поток).
- `src\hook.rs`: глобальный низкоуровневый хук клавиатуры.
- `src\app.rs`: интерфейс на egui/eframe.
- `src\i18n.rs`: тексты интерфейса (английский/русский/китайский).
- `src\keyboard.rs`: раскладка виртуальной клавиатуры.
- `src\sysinfo.rs`: автоопределение модели, платы и версии BIOS.
- `Cargo.toml`, `Cargo.lock`: описание проекта и зависимости.
- `LICENSE`: лицензия MIT.

## Примечания

- Проверено на Katana GF76 11UC с прошивкой EC `17L2EMS1.108041020…`.
- Программа работает на свой страх и риск: запись в EC − низкоуровневая операция, хотя использует штатный WMI-интерфейс производителя.
- Для сборки не нужны никакие SDK, кроме Rust MSVC toolchain и Windows SDK (обычно ставится вместе с Visual Studio Build Tools).

## Лицензия

[MIT](LICENSE) © 2026 Qrtew

---

# 中文

**适用于 MSI 单色（单区）笔记本键盘的背光驱动：4 级亮度和动画效果，无需 MSI Center 或第三方驱动。**

Windows · Rust · egui

**下载：** [MSI.Backlight.exe（最新版本）](https://github.com/Qrtew/msi-backlight/releases/latest)

## 这是什么

一款适用于带单色（例如红色）键盘背光的 MSI 笔记本的小工具。它通过厂商 WMI 接口 `MSI_ACPI` 直接与嵌入式控制器（EC）通信，因此不需要 MSI Center、Dragon Center、厂商服务或驱动。

已在 **MSI Katana GF76 11UC（主板 MS-17L2）** 上测试。型号、主板和 BIOS 版本会在任何 MSI 笔记本上自动检测；没有针对特定型号的硬编码。其他具有单区背光和 `MSI_ACPI` 类的 MSI 型号也可能可以使用（见“支持的型号”）。

## 功能

- **亮度**：4 级：`0 · 关闭`、`1 · 低`、`2 · 中`、`3 · 最高`。
- **背光效果**：
  - **静态**：保持所选亮度级别；
  - **呼吸**：平滑地渐暗和渐亮；
  - **脉冲**：像心跳一样的双重脉冲；
  - **频闪**：在最高和关闭之间快速闪烁；
  - **烛光**：随机自然闪烁；
  - **波浪**：流动的亮度波 `3→2→1→0→1→2`；
  - **按键反应**：按任意键时闪烁 `3→2→1`。
- **速度**：动画速度滑块 `×0.4…×3.0`。
- **虚拟键盘**：高亮按下的按键并显示最后按下的按键。全局低级钩子 `WH_KEYBOARD_LL` 在程序窗口未聚焦时也能工作。
- **硬件自动检测**：型号、主板和 BIOS 版本来自 UEFI 数据（Windows 注册表）；EC 固件版本来自控制器本身。没有针对特定型号的硬编码。
- **三种界面语言**：默认英语，右上角可切换俄语和中文。所选语言会在下次启动时记住（`%APPDATA%\MSI Backlight\lang.txt`）。
- **安全退出**：关闭窗口时恢复启动前的亮度级别。
- **单实例**：再次启动不会打开冲突的窗口。
- **独立 `.exe`**：不需要 Python、.NET、Visual C++ Redistributable 或其他依赖。

## 运行

双击 **`MSI Backlight.exe`**。

- 程序会自动请求管理员权限（UAC）：没有权限时 Windows 不允许通过 WMI `MSI_ACPI` 访问笔记本 EC。
- 再次启动时会显示“MSI Backlight 已在运行”。
- 关闭窗口时恢复原始亮度级别。窗口底部会显示该级别，例如：`关闭窗口时将恢复原始亮度级别（3 · 最高）。`
- 这些型号的背光是单区的：始终照亮整个键盘，硬件无法只点亮一个按键。虚拟键盘只是显示按键操作。

## 支持的型号

| 型号 | 主板 | 状态 |
|---|---|---|
| MSI Katana GF76 11UC | MS-17L2 | ✅ 已测试 |
| 其他具有单区背光和 `MSI_ACPI` 的 MSI 笔记本 | 不适用 | ⚠️ 可能可用，未测试 |

亮度由 EC 寄存器 `0xD3`（`0x80 | 级别`）控制。在其他 MSI 型号上该地址可能不同；此时程序会连接成功，但亮度可能不变或变化不正确。如果主板不是 `MS-17L2`，标题下方会显示黄色的“未验证型号”标记。

## 工作原理

- **访问 EC**：通过 WMI `root\wmi`，类 `MSI_ACPI`：
  - `Get_EC` → EC 固件版本；
  - `Get_Data` / `Set_Data` → 读写 EC 字节（`Package_32` 对象）。
- **亮度**：EC 寄存器 `0xD3`，值 `0x80 | 级别`（低 2 位：级别 `0…3`，`0x80`：启用位）。
- **线程**：UI（egui）↔ 效果引擎（写入 EC，并在退出时恢复原始级别）；单独线程运行键盘钩子及其消息循环。
- **键盘钩子**：winit（egui 窗口）默认注册键盘原始输入，导致程序窗口在前台时 Windows 不再调用 `WH_KEYBOARD_LL`。因此在创建窗口后移除键盘原始输入注册（`RIDEV_REMOVE`）；普通按键消息仍会像以前一样到达窗口，钩子在自己的窗口和其他窗口中都能重新工作。
- **EC 速度**：通过 WMI 每次操作约 4–6 毫秒，因此动画运行流畅，没有明显延迟。

## 从源码构建

需要安装 Rust（stable，`x86_64-pc-windows-msvc`）。在项目目录中：

```powershell
cargo build --release
```

生成的文件位于 `target\release\msi-backlight.exe`，可重命名为 `MSI Backlight.exe`。

依赖：`eframe 0.29.1`（egui + glow，精简功能）、`windows 0.62.2`（COM/WMI、钩子、Win32）。精确版本固定在 `Cargo.lock` 中。

## 命令行（诊断）

| 命令 | 作用 |
|---|---|
| `MSI Backlight.exe --selftest` | 测试读取/写入全部 4 个级别并恢复原始级别。 |
| `MSI Backlight.exe --status` | 输出 EC 固件版本和当前级别。 |
| `MSI Backlight.exe --smoke <秒> --log <文件>` | 打开窗口，N 秒后将结果写入文件并退出。 |
| `--log <文件>` | 将诊断输出写入文件（release 版本没有控制台；适合与 `--selftest`、`--status`、`--smoke` 一起使用）。 |

## 项目文件

- `src\main.rs`：入口、管理员提权、单实例保护、命令行模式。
- `src\ec.rs`：通过 WMI `MSI_ACPI` 访问 EC。
- `src\engine.rs`：亮度和效果引擎（单独线程）。
- `src\hook.rs`：全局低级键盘钩子。
- `src\app.rs`：基于 egui/eframe 的界面。
- `src\i18n.rs`：界面文本（英语/俄语/中文）。
- `src\keyboard.rs`：虚拟键盘布局。
- `src\sysinfo.rs`：型号、主板和 BIOS 版本的自动检测。
- `Cargo.toml`、`Cargo.lock`：项目描述和依赖。
- `LICENSE`：MIT 许可证。

## 注意事项

- 已在 Katana GF76 11UC 上测试，EC 固件为 `17L2EMS1.108041020…`。
- 使用风险自负：写入 EC 是低级操作，尽管使用的是厂商标准 WMI 接口。
- 构建不需要任何 SDK，只需要 Rust MSVC 工具链和 Windows SDK（通常随 Visual Studio Build Tools 一起安装）。

## 许可证

[MIT](LICENSE) © 2026 Qrtew
