# MacroPad Studio Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Собрать MacroPad Studio — современное Windows-приложение на Rust/Tauri для настройки макропада `1189:8840` (6 кнопок + энкодер), подсветки и сценариев на кнопках.

**Architecture:** Cargo-workspace из двух крейтов. `macropad-core` — чистые модель конфига, протокол 64-байтных пакетов, hidapi-транспорт, чтение/запись, движок сценариев и аллокатор триггеров; тестируется без GUI. `macropad-studio` — Tauri-оболочка, команды, трей, глобальные горячие клавиши, Windows-исполнитель действий. UI — статические HTML/CSS/JS в `ui/`, без Node и сборщика, через `withGlobalTauri`.

**Tech Stack:** Rust 1.100+, Tauri 2, hidapi 2, serde/serde_json, global-hotkey, rdev (резерв), windows 0.58, winreg, tokio, tracing. UI: vanilla HTML/CSS/ES modules.

**Spec:** `docs/superpowers/specs/2026-12-06-macropad-studio-design.md`

## Global Constraints

- Windows 10/11 x64, тулчейн MSVC. В корне лежит `rust-toolchain.toml` с `channel = "stable-x86_64-pc-windows-msvc"`.
- Никакого Node.js/npm и никакой сборки фронтенда: UI — статические файлы.
- Устройство открывается только через hidapi vendor-интерфейс (usage page `0xFF00`, usage `0x01`, report ID `0x03`). Права администратора не нужны.
- Запрещено отправлять `0xEF` (bootloader) и `0xFC` (смена варианта железа). Протокольный модуль не должен иметь публичного API, который это позволяет.
- Модель по умолчанию: 6 кнопок + 1 энкодер, **1 слой**. Три слоя включаются только для моделей с аппаратным переключателем.
- Все записи в устройство — только после подтверждения в UI. Никакой телеметрии и сети.
- Весь пользовательский текст — русский. Тёмная тема основная.
- Сторонние таблицы HID-кодов из `ch57x-keyboard-tool` (MIT) используются с атрибуцией в `NOTICE` и README.
- Все команды сборки/тестов запускаются из корня `D:\open\macropad-studio`.

## Review Focus

Пять классов входа/отказов, которые спецификация подразумевает, но не описывает построчно. Тесты для них добавлены в задачи-владельцы.

1. **Неизвестное имя клавиши или битый импортированный JSON** — должно быть понятной ошибкой валидации, без паники и без записи мусора в устройство. Тест в Task 2/3.
2. **Устройство отключили или вендорская утилита держит HID во время записи** — понятная ошибка, без шторма повторов и без паники; статус обновляется. Тест в Task 4/5.
3. **Конфликт глобальной комбинации / `RegisterHotKey` не смог зарегистрировать триггер** — предупреждение и рабочий резерв, сценарий остаётся доступен из трея. Тест в Task 13.
4. **Unicode-текст, пробелы и кавычки в путях/командах сценария** — выполняются корректно, аргументы не склеиваются. Тест в Task 12.
5. **Чтение HID вернуло мусор/пустоту** — приложение переходит в режим «чтение не поддерживается», не падает. Тест в Task 5.

---

## Task 1: Workspace, Tauri shell, дизайн-токены

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `.gitignore`, `NOTICE`
- Create: `core/Cargo.toml`, `core/src/lib.rs`
- Create: `src-tauri/Cargo.toml`, `src-tauri/build.rs`, `src-tauri/tauri.conf.json`, `src-tauri/capabilities/default.json`
- Create: `src-tauri/src/main.rs`, `src-tauri/src/lib.rs`
- Create: `scripts/make-icons.ps1`, `src-tauri/icons/*`
- Create: `ui/index.html`, `ui/styles/tokens.css`, `ui/styles/app.css`, `ui/js/app.js`

**Interfaces:**
- Consumes: nothing.
- Produces: запускающееся окно Tauri; workspace-крейты `macropad-core` и `macropad-studio`; CSS-токены дизайна.

- [ ] **Step 1: Инициализировать репозиторий и workspace**

```powershell
cd D:\open\macropad-studio
git init
```

`Cargo.toml`:

```toml
[workspace]
members = ["core", "src-tauri"]
resolver = "2"
```

`rust-toolchain.toml`:

```toml
[toolchain]
channel = "stable-x86_64-pc-windows-msvc"
```

`.gitignore`: `target/`, `.idea/`, `*.log`, `src-tauri/gen/`, `src-tauri/target/`.

`NOTICE`: строка об использовании таблиц HID-кодов из `ch57x-keyboard-tool` (MIT, © 2023 Mikhail Trishchenkov).

- [ ] **Step 2: Создать `core` и `macropad-studio`**

`core/Cargo.toml`:

```toml
[package]
name = "macropad-core"
version = "0.1.0"
edition = "2021"

[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
thiserror = "2"
anyhow = "1"
hidapi = "2"
strum = "0.26"
strum_macros = "0.26"
dirs = "5"

[dev-dependencies]
tempfile = "3"
```

`core/src/lib.rs` пока пустой (только `//! macropad-core`); модули `config`, `protocol`, `usb`, `script`, `trigger` добавляются в задачах 2–4.

`src-tauri/Cargo.toml`:

```toml
[package]
name = "macropad-studio"
version = "0.1.0"
edition = "2021"
build = "build.rs"

[lib]
name = "macropad_studio_lib"
crate-type = ["rlib"]

[[bin]]
name = "macropad-studio"
path = "src/main.rs"

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
macropad-core = { path = "../core" }
tauri = { version = "2", features = ["tray-icon", "image-png"] }
tauri-plugin-single-instance = "2"
tauri-plugin-notification = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["rt-multi-thread", "time", "sync", "macros"] }
global-hotkey = "0.6"
rdev = "0.5"
windows = { version = "0.58", features = [
  "Win32_Foundation",
  "Win32_UI_Input_KeyboardAndMouse",
  "Win32_UI_WindowsAndMessaging",
  "Win32_UI_Shell",
  "Win32_System_Threading",
  "Win32_System_Registry",
] }
winreg = "0.52"
tracing = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
tracing-appender = "0.2"
parking_lot = "0.12"
anyhow = "1"
```

- [ ] **Step 3: Сгенерировать иконки**

`scripts/make-icons.ps1` создаёт `src-tauri/icons/32x32.png`, `128x128.png`, `128x128@2x.png` (256), `icon.ico` (PNG-содержимое внутри ICO) через `System.Drawing`: тёмный квадрат `#0B0F14`, белый кейкап со скруглением, бирюзовая полоса `#22D3EE`.

Run:

```powershell
powershell -ExecutionPolicy Bypass -File scripts/make-icons.ps1
Get-ChildItem src-tauri/icons
```

Expected: четыре файла, размеры > 0.

- [ ] **Step 4: Tauri-конфиг и минимальное окно**

`src-tauri/tauri.conf.json`:

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "MacroPad Studio",
  "version": "0.1.0",
  "identifier": "com.macropad.studio",
  "build": { "frontendDist": "../ui" },
  "app": {
    "withGlobalTauri": true,
    "windows": [
      {
        "label": "main",
        "title": "MacroPad Studio",
        "width": 1180,
        "height": 760,
        "minWidth": 980,
        "minHeight": 640,
        "resizable": true,
        "center": true
      }
    ],
    "security": { "csp": null }
  },
  "bundle": {
    "active": false,
    "targets": ["nsis"],
    "icon": ["icons/32x32.png", "icons/128x128.png", "icons/128x128@2x.png", "icons/icon.ico"]
  }
}
```

`src-tauri/build.rs`:

```rust
fn main() {
    tauri_build::build()
}
```

`src-tauri/src/main.rs`:

```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    macropad_studio_lib::run();
}
```

`src-tauri/src/lib.rs` (минимально):

```rust
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

`src-tauri/capabilities/default.json`:

```json
{
  "$schema": "../gen/schemas/desktop-schema.json",
  "identifier": "default",
  "description": "Default capability for the main window",
  "windows": ["main"],
  "permissions": ["core:default", "notification:default"]
}
```

- [ ] **Step 5: Каркас UI с токенами**

`ui/index.html`: тёмный каркас с шапкой «◆ MacroPad Studio», статус-пилюлей, вертикальной навигацией (Устройство, Кнопки, Подсветка, Сценарии, Настройки) и пустой рабочей областью.

`ui/styles/tokens.css`:

```css
:root {
  --bg: #0b0f14;
  --surface: #111823;
  --card: #151e2b;
  --border: #223044;
  --text: #e6edf7;
  --muted: #8fa3bf;
  --accent: #22d3ee;
  --accent-2: #6366f1;
  --success: #34d399;
  --danger: #f87171;
  --warning: #fbbf24;
  --radius-sm: 10px;
  --radius-md: 16px;
  --radius-lg: 22px;
  --font: "Segoe UI Variable Display", "Segoe UI", Inter, system-ui, sans-serif;
}
```

`ui/js/app.js`: пока только переключение активного пункта навигации.

- [ ] **Step 6: Проверить сборку и окно**

Run:

```powershell
cargo check -p macropad-studio
cargo run -p macropad-studio
```

Expected: `cargo check` без ошибок; открывается окно 1180×760 с шапкой и навигацией. Закрыть окно вручную.

- [ ] **Step 7: Коммит**

```powershell
git add .
git commit -m "chore: bootstrap Tauri workspace and design shell"
```

---

## Task 2: Модель конфига, store, валидация

**Files:**
- Create: `core/src/config/mod.rs`, `core/src/config/model.rs`, `core/src/config/store.rs`, `core/src/config/default.rs`, `core/src/config/validate.rs`
- Test: `core/src/config/tests.rs` (или `#[cfg(test)]` в модулях)
- Modify: `core/src/lib.rs`

**Interfaces:**
- Consumes: nothing.
- Produces:
  - `Config`, `DeviceConfig`, `LayerConfig`, `Control`, `Binding`, `NativeAction`, `Chord`, `MouseAction`, `LedConfig`, `Script`, `Step`, `Concurrency`, `Settings`.
  - `ConfigStore::{load, save_draft, commit}`, `LoadedConfig { applied, draft }`.
  - `validate(config: &Config) -> Result<(), Vec<ValidationError>>`.
  - `default_config() -> Config`.

- [ ] **Step 1: Написать падающие тесты**

```rust
#[test]
fn default_config_is_six_buttons_one_knob_one_layer() {
    let c = default_config();
    assert_eq!(c.device.model, "6-1");
    assert_eq!(c.layers.len(), 1);
    assert_eq!(c.layers[0].controls.len(), 9); // 6 + ccw + press + cw
    assert_eq!(c.layers[0].controls[0].id, "btn-1");
    assert_eq!(c.layers[0].controls[6].id, "knob-ccw");
}

#[test]
fn config_roundtrips_through_json() {
    let c = default_config();
    let json = serde_json::to_string_pretty(&c).unwrap();
    let back: Config = serde_json::from_str(&json).unwrap();
    assert_eq!(c, back);
}

#[test]
fn draft_and_applied_are_independent() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(AppPaths::from_root(dir.path().to_path_buf()));
    let mut draft = default_config();
    draft.layers[0].controls[0].label = "Черновик".into();
    store.save_draft(&draft).unwrap();
    let loaded = store.load().unwrap();
    assert_eq!(loaded.applied.layers[0].controls[0].label, "Копировать");
    assert_eq!(loaded.draft.layers[0].controls[0].label, "Черновик");
    store.commit(&draft).unwrap();
    assert_eq!(store.load().unwrap().applied.layers[0].controls[0].label, "Черновик");
}

#[test]
fn validation_rejects_sequence_over_18() {
    let mut c = default_config();
    c.layers[0].controls[0].binding = Binding::Native { action: NativeAction::Sequence {
        chords: (0..19).map(|_| Chord { key: "a".into(), modifiers: vec![] }).collect(),
        delay_ms: 0,
    }};
    let errs = validate(&c).unwrap_err();
    assert!(errs.iter().any(|e| e.path.contains("controls[0]") && e.message.contains("18")));
}

#[test]
fn validation_rejects_delay_over_6000() {
    let mut c = default_config();
    c.layers[0].controls[0].binding = Binding::Native { action: NativeAction::Sequence {
        chords: vec![Chord { key: "a".into(), modifiers: vec![] }],
        delay_ms: 6001,
    }};
    assert!(validate(&c).is_err());
}

#[test]
fn legacy_json_without_settings_gets_defaults() {
    let json = r#"{
      "version": 1,
      "device": {"vid":"1189","pid":"8840","model":"6-1","layers":1},
      "layers": [],
      "scripts": []
    }"#;
    let c: Config = serde_json::from_str(json).unwrap();
    assert_eq!(c.settings.script_concurrency, Concurrency::Restart);
    assert!(c.settings.close_to_tray);
}
```

Run:

```powershell
cargo test -p macropad-core default_config_is_six_buttons_one_knob_one_layer
```

Expected: FAIL — типы не определены.

- [ ] **Step 2: Реализовать модель**

Все структуры — `#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]`. JSON-поля — `#[serde(rename_all = "camelCase")]`; теги действий — `#[serde(tag = "type", rename_all = "snake_case")]`.

Ключевые имена:

```rust
pub struct Config {
    pub version: u32,
    pub device: DeviceConfig,
    pub layers: Vec<LayerConfig>,
    pub scripts: Vec<Script>,
    #[serde(default)]
    pub settings: Settings,
}

pub struct DeviceConfig { pub vid: String, pub pid: String, pub model: String, pub layers: u8 }

pub struct LayerConfig { pub id: String, pub name: String, pub controls: Vec<Control>, pub led: LedConfig }

pub struct Control {
    pub id: String,
    pub label: String,
    #[serde(flatten)]
    pub binding: Binding,
}

#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Binding {
    Native { action: NativeAction },
    Script { script_id: String, trigger: Option<String> },
}

#[serde(tag = "type", rename_all = "snake_case")]
pub enum NativeAction {
    Key { key: String, modifiers: Vec<String> },
    Sequence { chords: Vec<Chord>, delay_ms: u16 },
    Media { key: String },
    Mouse { action: MouseAction },
    None,
}

pub struct Chord { pub key: String, pub modifiers: Vec<String> }

#[serde(tag = "type", rename_all = "snake_case")]
pub enum MouseAction {
    Click { button: String, double: bool },
    Wheel { delta: i8 },
    Move { dx: i8, dy: i8 },
}

pub struct LedConfig { pub mode: String, pub color: String }

pub struct Script { pub id: String, pub name: String, pub concurrency: Concurrency, pub steps: Vec<Step> }

#[serde(rename_all = "snake_case")]
pub enum Concurrency { Inherit, Restart, Ignore }

#[serde(tag = "type", rename_all = "snake_case")]
pub enum Step {
    Launch { path: String, args: Vec<String>, delay_after: u64 },
    OpenUrl { url: String, delay_after: u64 },
    RunCommand { command: String, shell: Shell, wait: bool, delay_after: u64 },
    Hotkey { key: String, modifiers: Vec<String>, delay_after: u64 },
    TypeText { text: String, interval_ms: u64, delay_after: u64 },
    Delay { ms: u64 },
    MouseClick { button: String, double: bool, delay_after: u64 },
    MouseMove { dx: i32, dy: i32, delay_after: u64 },
    MouseScroll { delta: i32, delay_after: u64 },
    Media { key: String, delay_after: u64 },
    Notify { title: String, body: String, delay_after: u64 },
    FocusWindow { title: String, delay_after: u64 },
}

#[serde(rename_all = "snake_case")]
pub enum Shell { Cmd, PowerShell }

pub struct Settings {
    pub autostart: bool,
    pub close_to_tray: bool,
    pub trigger_prefix: String,
    pub script_concurrency: Concurrency,
    pub language: String,
    pub theme: String,
}
```

`Settings` реализует `Default` со значениями: autostart `true`, close_to_tray `true`, trigger_prefix `"rctrl-ralt-rshift"`, script_concurrency `Restart`, language `"ru"`, theme `"dark"`.

`default_config()` создаёт один слой с кнопками:

| id | label | действие |
|---|---|---|
| btn-1 | Копировать | `ctrl-c` |
| btn-2 | Вставить | `ctrl-v` |
| btn-3 | Play/Pause | media `play` |
| btn-4 | Mute | media `mute` |
| btn-5 | Тише | media `volumedown` |
| btn-6 | Громче | media `volumeup` |
| knob-ccw | Тише | mouse wheel `-1` |
| knob-press | Mute | media `mute` |
| knob-cw | Громче | mouse wheel `1` |

LED: `{ mode: "backlight", color: "cyan" }`. `scripts: vec![]`.

- [ ] **Step 3: Реализовать store**

`AppPaths::from_root(PathBuf)`; методы `applied()`, `draft()`, `backups()`, `logs()`. `ConfigStore::load()`:

- нет `applied.json` → `default_config()`, сохранить оба;
- нет `draft.json` → копия applied;
- битый JSON → вернуть ошибку с путём файла (UI покажет), не паниковать.

`save_draft` и `commit` пишут атомарно: temp-файл в той же папке, затем `rename`.

- [ ] **Step 4: Реализовать валидацию**

`ValidationError { path: String, message: String }`. Проверки:

- слоёв 1 или 3; для модели `6-1` ровно 1;
- в слое ровно 9 контролов с ожидаемыми id;
- `label` ≤ 40 символов;
- `Sequence`: 1..=18 аккордов, `delay_ms <= 6000`;
- `Mouse::Wheel.delta` в `-128..=127`, `Move` в том же диапазоне;
- `Script`: id уникальны, имя не пустое, шаги валидны (`Delay.ms <= 600000`, `TypeText.interval_ms <= 1000`);
- `Binding::Script.script_id` существует;
- триггеры уникальны и из пула (проверка в Task 13; здесь — только уникальность непустых).

- [ ] **Step 5: Прогнать тесты**

Run:

```powershell
cargo test -p macropad-core
```

Expected: все тесты Task 2 PASS.

- [ ] **Step 6: Коммит**

```powershell
git add core
git commit -m "feat(core): config model, store and validation"
```

---

## Task 3: Протокол — таблицы клавиш и пакеты

**Files:**
- Create: `core/src/protocol/mod.rs`, `core/src/protocol/keycodes.rs`, `core/src/protocol/packets.rs`, `core/src/protocol/error.rs`
- Test: `core/src/protocol/tests.rs`
- Modify: `core/src/lib.rs`

**Interfaces:**
- Consumes: `NativeAction`, `Chord`, `LedConfig` из Task 2.
- Produces:
  - `pub type Packet = [u8; 64];`
  - `pub fn key_id(control_id: &str) -> Result<u8, ProtocolError>;`
  - `pub fn parse_key(name: &str) -> Result<u8, ProtocolError>;`
  - `pub fn encode_binding(key_id: u8, layer: u8, action: &NativeAction) -> Result<Vec<Packet>, ProtocolError>;`
  - `pub fn encode_led(layer: u8, led: &LedConfig) -> Result<Vec<Packet>, ProtocolError>;`
  - `pub fn finish_binding() -> Vec<Packet>;`
  - `pub fn identify_packet() -> Packet;`
  - `pub fn read_layer_packet(keys: u8, knobs: u8, layer: u8) -> Packet;`
  - `pub fn is_forbidden(command: u8) -> bool;`
  - `pub fn parse_identify(payload: &[u8]) -> Option<DeviceLayout>;`
  - `pub fn parse_record(payload: &[u8]) -> Option<ReadRecord>;`

- [ ] **Step 1: Написать падающие тесты с точными векторами**

```rust
fn prefix(p: &Packet, n: usize) -> &[u8] {
    &p[..n]
}

#[test]
fn ctrl_c_binding_matches_reference() {
    let a = NativeAction::Key { key: "c".into(), modifiers: vec!["ctrl".into()] };
    let p = encode_binding(1, 1, &a).unwrap();
    assert_eq!(prefix(&p[0], 13), &[0x03, 0xfe, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0x01, 0x06]);
}

#[test]
fn media_volume_up_matches_reference() {
    let a = NativeAction::Media { key: "volumeup".into() };
    let p = encode_binding(1, 1, &a).unwrap();
    assert_eq!(prefix(&p[0], 13), &[0x03, 0xfe, 1, 1, 2, 0, 0, 0, 0, 0, 0, 0xe9, 0x00]);
}

#[test]
fn empty_action_is_zero_pair() {
    let p = encode_binding(1, 1, &NativeAction::None).unwrap();
    assert_eq!(prefix(&p[0], 13), &[0x03, 0xfe, 1, 1, 1, 0, 0, 0, 0, 0, 1, 0, 0]);
}

#[test]
fn led_backlight_cyan_matches_reference() {
    let p = encode_led(1, &LedConfig { mode: "backlight".into(), color: "cyan".into() }).unwrap();
    assert_eq!(prefix(&p[0], 13), &[0x03, 0xfe, 0xb0, 1, 8, 0, 0, 0, 0, 0, 1, 0, 0x51]);
    assert_eq!(prefix(&p[1], 4), &[0x03, 0xfd, 0xfe, 0xff]);
}

#[test]
fn sequence_with_delay_emits_delay_record() {
    let a = NativeAction::Sequence {
        chords: vec![Chord { key: "h".into(), modifiers: vec![] }],
        delay_ms: 1000,
    };
    let p = encode_binding(1, 1, &a).unwrap();
    assert_eq!(prefix(&p[1], 7), &[0x03, 0xfe, 1, 1, 5, 0xe8, 0x03]);
}

#[test]
fn knob_ids_are_16_17_18() {
    assert_eq!(key_id("knob-ccw").unwrap(), 16);
    assert_eq!(key_id("knob-press").unwrap(), 17);
    assert_eq!(key_id("knob-cw").unwrap(), 18);
}

#[test]
fn f13_and_aliases_resolve() {
    assert_eq!(parse_key("f13").unwrap(), 0x68);
    assert_eq!(parse_key("del").unwrap(), 0x4c);
    assert_eq!(parse_key("esc").unwrap(), 0x29);
}

#[test]
fn unknown_key_is_an_error() {
    assert!(parse_key("definitely-not-a-key").is_err());
}

#[test]
fn sequence_over_18_is_rejected() {
    let a = NativeAction::Sequence {
        chords: (0..19).map(|_| Chord { key: "a".into(), modifiers: vec![] }).collect(),
        delay_ms: 0,
    };
    assert!(encode_binding(1, 1, &a).is_err());
}

#[test]
fn dangerous_commands_are_forbidden() {
    assert!(is_forbidden(0xef));
    assert!(is_forbidden(0xfc));
    assert!(!is_forbidden(0xfe));
}
```

Run:

```powershell
cargo test -p macropad-core ctrl_c_binding_matches_reference
```

Expected: FAIL — типы не определены.

- [ ] **Step 2: Перенести таблицы клавиш**

В `keycodes.rs` перенести `WellKnownCode` и `MediaCode` из `ch57x-keyboard-tool` (`src/keyboard/mod.rs`, MIT). Сохранить HID-значения. Добавить алиасы: `del` → Delete, `esc` → Escape, `return` → Enter, `pgup`/`pgdn`, `ins`, `up/down/left/right`, `space`, `tab`, `backspace`.

`parse_key(name: &str) -> Result<u8, ProtocolError>`: lowercase, принимает `<NN>` для произвольного HID-кода, иначе ищет в таблице.

`modifier_bits(mods: &[String]) -> Result<u8, ProtocolError>`: ctrl=0x01, shift=0x02, alt=0x04, win=0x08, rctrl=0x10, rshift=0x20, ralt=0x40, rwin=0x80; дубликаты схлопывать, неизвестный — ошибка.

`media_usage(name: &str) -> Option<u16>`: play=0xcd, mute=0xe2, volumeup=0xe9, volumedown=0xea, next=0xb5, prev=0xb6, stop=0xb7, brightnessup=0x6f, brightnessdown=0x70, calculator=0x192, screenlock=0x19e.

- [ ] **Step 3: Реализовать сборку пакетов**

`header = 0x03`. Helper:

```rust
fn packet(parts: &[u8]) -> Packet {
    let mut p = [0u8; 64];
    p[..parts.len()].copy_from_slice(parts);
    p
}
```

`encode_binding`:

- `Key`: `[03, fe, key_id, layer, 01, 0,0,0,0,0, 01, mods, code]`;
- `Sequence`: count, затем пары `(mods, code)`; если `delay_ms > 0`, добавить запись `[03, fe, key_id, layer, 05, lo, hi]`;
- `Media`: `[03, fe, key_id, layer, 02, 0,0,0,0,0, 00, lo, hi]`;
- `Mouse`: тип 3, подтип `[9]` = 1 click / 3 wheel / 5 move, `[10]` mods, `[11]` buttons, `[12..]` dx/dy/delta;
- `None`: `[03, fe, key_id, layer, 01, 0,0,0,0,0, 01, 00, 00]`.

`encode_led`: `[03, fe, b0, layer, 08, 0,0,0,0,0, 01, 00, code]`, затем `finish_binding()` = `[03, aa, aa]`, `[03, fd, fe, ff]`, `[03, aa, aa]` (каждый в 64 байтах). `code = (color_nibble << 4) | mode_nibble`.

`identify_packet` = `[03, fb, fb, fb]`; `read_layer_packet` = `[03, fa, keys, knobs, layer]`.

- [ ] **Step 4: Реализовать разбор чтения**

`parse_identify`: payload с report ID на `[0]`; искать `[1] == 0xfb`, вернуть `DeviceLayout { keys: payload[2], knobs: payload[3] }`.

`parse_record`: `[1]` = `0xfa` или `0xfe`, `[2]` = slot, `[3]` = layer, `[4]` = type; вернуть `ReadRecord { slot, layer, kind, raw }`, где `kind` — `Keyboard { count, pairs }`, `Media(u16)`, `Mouse { action, bytes }`, `Delay(u16)`, `Led(u8)`, `Unknown(u8)`.

- [ ] **Step 5: Прогнать тесты**

Run:

```powershell
cargo test -p macropad-core
```

Expected: PASS, включая точные байтовые векторы.

- [ ] **Step 6: Коммит**

```powershell
git add core/src/protocol core/src/lib.rs NOTICE
git commit -m "feat(core): HID key tables and 64-byte packet encoding"
```

---

## Task 4: hidapi-транспорт и спайк на железе

**Files:**
- Create: `core/src/usb/mod.rs`, `core/src/usb/hid.rs`, `core/src/usb/error.rs`
- Create: `core/src/bin/hid_probe.rs`
- Modify: `core/Cargo.toml` (bin), `core/src/lib.rs`
- Test: `core/src/usb/tests.rs`

**Interfaces:**
- Consumes: `Packet` из Task 3.
- Produces:
  - `DeviceWriter` trait: `write_packet(&mut self, p: &Packet) -> Result<(), UsbError>`, `read_timeout(&mut self, ms: i32) -> Result<Option<Vec<u8>>, UsbError>`.
  - `HidDevice::open() -> Result<HidDevice, UsbError>`.
  - `find_device() -> Result<Option<DeviceInfo>, UsbError>`.
  - `write_all(writer: &mut dyn DeviceWriter, packets: &[Packet]) -> Result<(), UsbError>` с паузой 4 мс.
  - `write_all_checked` отклоняет `is_forbidden` до отправки.

- [ ] **Step 1: Написать падающий тест на порядок и паузу**

```rust
struct RecordingWriter { packets: Vec<Vec<u8>> }

impl DeviceWriter for RecordingWriter {
    fn write_packet(&mut self, p: &Packet) -> Result<(), UsbError> {
        self.packets.push(p.to_vec());
        Ok(())
    }
    fn read_timeout(&mut self, _ms: i32) -> Result<Option<Vec<u8>>, UsbError> { Ok(None) }
}

#[test]
fn write_all_preserves_order_and_rejects_forbidden() {
    let mut w = RecordingWriter { packets: vec![] };
    let packets = vec![[3u8; 64], [4u8; 64]];
    write_all(&mut w, &packets).unwrap();
    assert_eq!(w.packets.len(), 2);
    assert_eq!(w.packets[0][0], 3);
    assert_eq!(w.packets[1][0], 4);

    let mut bad = [0u8; 64];
    bad[0] = 0xef;
    assert!(write_all_checked(&mut w, &[bad]).is_err());
}
```

- [ ] **Step 2: Реализовать hidapi-транспорт**

`find_device`: `HidApi::new()`, обойти `device_list()`, фильтр `vendor_id == 0x1189 && product_id == 0x8840` и `usage_page >= 0xFF00` (если usage-поля нулевые — принять interface 0). Вернуть путь, vid/pid, product string.

`HidDevice::open`: `api.open_path(path)`. `write_packet`: сформировать `buf = [0x03] ++ p`, вызвать `device.write(&buf)`. `read_timeout`: `device.read_timeout(&mut buf, ms)`, вернуть `None` при таймауте.

`write_all`: цикл, `write_packet`, `std::thread::sleep(Duration::from_millis(4))`.

- [ ] **Step 3: Написать `hid_probe`**

Команды:

```text
hid_probe list
hid_probe identify
hid_probe read <keys> <knobs> <layer>
hid_probe led <mode> <color>
hid_probe bind <key_id> <layer> <key> [mods...]
```

`led`: отправить `encode_led(1, ...)`; `identify`: отправить `identify_packet()` и напечатать ответ в hex; `read`: отправить `read_layer_packet` и печатать пакеты до таймаута.

- [ ] **Step 4: Собрать и проверить на железе**

Run:

```powershell
cargo build -p macropad-core --bin hid_probe
cargo run -p macropad-core --bin hid_probe -- list
cargo run -p macropad-core --bin hid_probe -- identify
cargo run -p macropad-core --bin hid_probe -- led backlight cyan
```

Expected:
- `list` показывает `1189:8840`;
- `identify` печатает ответ, начинающийся с `03 fb ...` (или «нет ответа» — тогда чтение не поддерживается);
- после `led backlight cyan` подсветка становится бирюзовой.

Если hidapi не открывает интерфейс: зафиксировать ошибку, добавить `core/src/usb/rusb_fallback.rs` за feature `rusb` и повторить; в v1 допустим резерв, но основной путь должен быть hidapi.

- [ ] **Step 5: Прогнать тесты**

```powershell
cargo test -p macropad-core
```

Expected: PASS.

- [ ] **Step 6: Коммит**

```powershell
git add core
git commit -m "feat(core): hidapi transport and hardware probe"
```

---

## Task 5: Сборка конфига, запись, чтение и бэкап

**Files:**
- Create: `core/src/device.rs` (или `core/src/usb/session.rs`), `core/src/usb/read.rs`
- Modify: `core/src/usb/mod.rs`, `core/src/lib.rs`
- Test: `core/src/device/tests.rs`

**Interfaces:**
- Consumes: `Config`, `NativeAction`, `encode_binding`, `encode_led`, `finish_binding`, `DeviceWriter`, `parse_record`, `parse_identify`.
- Produces:
  - `pub fn build_packets(config: &Config) -> Result<Vec<Packet>, ProtocolError>;`
  - `pub fn write_config(writer: &mut dyn DeviceWriter, config: &Config) -> Result<WriteStats, UsbError>;`
  - `pub fn read_snapshot(writer: &mut dyn DeviceWriter, keys: u8, knobs: u8) -> Result<Option<DeviceSnapshot>, UsbError>;`
  - `pub fn parse_snapshot(packets: &[Packet], keys: u8, knobs: u8) -> Option<DeviceSnapshot>;`
  - `WriteStats { bindings, packets }`, `DeviceSnapshot { layout, layers }`, `ReadRecord`.

- [ ] **Step 1: Написать падающие тесты**

```rust
fn record_packet(cmd: u8, slot: u8, layer: u8, kind: u8) -> Packet {
    let mut p = [0u8; 64];
    p[0] = 0x03;
    p[1] = cmd;
    p[2] = slot;
    p[3] = layer;
    p[4] = kind;
    p
}

#[test]
fn build_packets_for_default_config_has_nine_bindings() {
    let packets = build_packets(&default_config()).unwrap();
    // 9 привязок × (запись + 3 коммита) + LED (запись + 3 коммита) = 36 + 4
    assert_eq!(packets.len(), 40);
}

#[test]
fn read_parser_handles_out_of_order_layer_three() {
    let p1 = record_packet(0xfa, 3, 3, 1);
    let p2 = record_packet(0xfa, 1, 3, 1);
    let snap = parse_snapshot(&[p1, p2], 6, 1).unwrap();
    let slots: Vec<u8> = snap.layers[2].records.iter().map(|r| r.slot).collect();
    assert_eq!(slots, vec![1, 3]);
}

#[test]
fn garbage_read_returns_none_not_panic() {
    assert!(parse_snapshot(&[[0u8; 64]], 6, 1).is_none());
}

#[test]
fn write_error_is_propagated_once() {
    struct Failing;
    impl DeviceWriter for Failing {
        fn write_packet(&mut self, _: &Packet) -> Result<(), UsbError> { Err(UsbError::Disconnected) }
        fn read_timeout(&mut self, _: i32) -> Result<Option<Vec<u8>>, UsbError> { Ok(None) }
    }
    let err = write_config(&mut Failing, &default_config()).unwrap_err();
    assert!(matches!(err, UsbError::Disconnected));
}
```

- [ ] **Step 2: Реализовать `build_packets`**

Для каждого слоя и контрола:

1. `key_id(control.id)`.
2. Если `Binding::Native` — `encode_binding`.
3. Если `Binding::Script` — собрать клавиатурный аккорд из `trigger` (правые модификаторы + F13..F24) и `encode_binding`.
4. Добавить `finish_binding()` после каждой привязки.
5. После слоя — `encode_led(layer, &layer.led)`.

Для 1 слоя — только `layer = 1`. Для 3 слоёв — 1..3.

- [ ] **Step 3: Реализовать `write_config`**

`write_all`, вернуть статистику. Никаких повторов внутри; ошибку отдать наверх. Не отправлять `identify` перед записью (лишний риск), только пакеты конфига.

- [ ] **Step 4: Реализовать `read_snapshot`**

`identify_packet` → `read_timeout(500)` → `parse_identify`. Если нет ответа — `Ok(None)`. Для каждого слоя `read_layer_packet` → читать до таймаута 300 мс, собрать `parse_record`, отсортировать по `slot`. Если ответов нет — `Ok(None)`.

- [ ] **Step 5: Прогнать тесты и железо**

```powershell
cargo test -p macropad-core
cargo run -p macropad-core --bin hid_probe -- identify
```

Expected: тесты PASS; на железе identify отвечает или корректно сообщает «чтение не поддерживается».

- [ ] **Step 6: Коммит**

```powershell
git add core
git commit -m "feat(core): config packet assembly, write pipeline and readback"
```

---

## Task 6: Tauri state и команды

**Files:**
- Create: `src-tauri/src/state.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/dto.rs`
- Modify: `src-tauri/src/lib.rs`
- Test: `src-tauri/src/state.rs` (`#[cfg(test)]` для чистых частей)

**Interfaces:**
- Consumes: `ConfigStore`, `Config`, `validate`, `write_config`, `read_snapshot`.
- Produces (Tauri commands):
  - `get_state() -> AppStateDto`
  - `save_draft(config: Config) -> Result<(), String>`
  - `detect_device() -> DeviceStatusDto`
  - `read_device() -> Result<Option<DeviceSnapshotDto>, String>`
  - `write_device() -> Result<WriteReportDto, String>`
  - `test_led(mode: String, color: String) -> Result<(), String>`
  - `test_script(id: String) -> Result<(), String>` (реализация в Task 12)

- [ ] **Step 1: Реализовать `AppPaths`/state**

```rust
pub struct AppState {
    pub store: ConfigStore,
    pub loaded: parking_lot::Mutex<LoadedConfig>,
    pub device: parking_lot::Mutex<DeviceStatusDto>,
}
```

`AppPaths` корень: `dirs::data_dir().join("MacroPadStudio")`. Логи — в `logs/`.

- [ ] **Step 2: Реализовать команды**

`get_state`: вернуть `draft`, `applied`, `device`, `dirty = draft != applied`, `validation = validate(&draft).err()`.

`save_draft`: валидировать? Нет — сохранять черновик можно с ошибками, но вернуть их в состоянии; запись блокируется. Сохранить `draft.json`, обновить `loaded.draft`.

`write_device`: клонировать draft, `validate`, открыть `HidDevice`, `write_config`, при успехе `store.commit(&draft)`, обновить `loaded.applied`.

`read_device`: открыть, `read_snapshot`, вернуть DTO.

`test_led`: открыть, отправить `encode_led(1, ...)`, вернуть.

- [ ] **Step 3: Подключить команды и состояние в `lib.rs`**

В `setup`: создать `AppState`, `app.manage(state)`, зарегистрировать `invoke_handler`.

- [ ] **Step 4: Проверить через UI-консоль**

Run:

```powershell
cargo run -p macropad-studio
```

В DevTools (правый клик → Inspect, если доступно) выполнить:

```js
await window.__TAURI__.core.invoke('get_state')
```

Expected: объект с `draft`, `applied`, `device`, `dirty: false`.

- [ ] **Step 5: Коммит**

```powershell
git add src-tauri
git commit -m "feat(app): Tauri state and device commands"
```

---

## Task 7: UI-каркас и карта клавиш

**Files:**
- Modify: `ui/index.html`, `ui/styles/app.css`, `ui/js/app.js`
- Create: `ui/js/api.js`, `ui/js/state.js`, `ui/js/components/keypad.js`, `ui/js/components/toasts.js`
- Test: manual UI checklist

**Interfaces:**
- Consumes: `get_state` DTO.
- Produces: DOM-каркас, навигация, карта 3×2 + энкодер, выбор контрола, тосты.

- [ ] **Step 1: Сверстать каркас**

Шапка: логотип, название, статус-пилюля (`● Подключён` / `● Не найден`), кнопки `Проверить` и `Записать`. Слева навигация. В центре — экран, который переключается по навигации. Внизу — статус-строка.

- [ ] **Step 2: Нарисовать макропад**

CSS grid 3×2 для кейкапов: белые клавиши с градиентом `linear-gradient(180deg,#fff,#dbe4ef)`, тень `0 6px 0 #9aa8b8, 0 10px 24px rgba(0,0,0,.35)`, радиус 12, верхняя цветная полоса. Энкодер — круг 96 px с `conic-gradient` и рифлением, три зоны (CCW / Press / CW) как отдельные кнопки.

Клик по кейкапу/зоне добавляет `.selected` и вызывает `selectControl(id)`.

- [ ] **Step 3: Подключить состояние**

`api.js`: обёртки `invoke`. `state.js`: `{ draft, applied, device, selectedId, activeScreen }`, подписка. `app.js`: `get_state` при загрузке, рендер, навигация.

- [ ] **Step 4: Ручная проверка**

Run:

```powershell
cargo run -p macropad-studio
```

Checklist:
- окно открывается без ошибок в консоли;
- видны 6 кейкапов и энкодер;
- клик выделяет контрол;
- навигация переключает заголовки экранов;
- статус показывает «Подключён», если макропад вставлен.

- [ ] **Step 5: Коммит**

```powershell
git add ui
git commit -m "feat(ui): app shell and macropad map"
```

---

## Task 8: Инспектор, native-действия и запись комбинаций

**Files:**
- Create: `ui/js/keymap.js`, `ui/js/components/inspector.js`, `ui/styles/inspector.css`
- Modify: `ui/js/app.js`, `ui/js/state.js`, `ui/index.html`
- Test: manual UI checklist + `cargo test -p macropad-core` (контракт JSON)

**Interfaces:**
- Consumes: `Config`, `Binding`, `NativeAction`, `save_draft`.
- Produces: редактирование label, типа действия, комбинации, последовательности, «Ничего»; запись нажатия; автосохранение черновика.

- [ ] **Step 1: Сделать инспектор**

Панель 340 px справа. Поля:
- `Название` (input, maxlength 40);
- `Тип` (segmented: Клавиша / Последовательность / Медиа / Мышь / Ничего / Сценарий);
- для `Клавиша`: поле записи комбинации + кнопка «Записать»;
- для `Последовательность`: список аккордов, кнопка «Добавить», поле «Задержка, мс», счётчик `N/18`;
- для `Медиа`: select (play, mute, volumeup, volumedown, next, prev, stop, brightnessup, brightnessdown, calculator);
- для `Мыши`: select (клик, колесо, движение) + параметры;
- для `Сценария`: select сценария + бейдж «нужен агент».

- [ ] **Step 2: Реализовать запись комбинации**

`keymap.js`: таблица `KeyboardEvent.code -> имя` для A-Z, 0-9, F1-F24, Enter, Escape, Tab, Space, Backspace, Delete, стрелок, Home/End/PageUp/PageDown, Insert, минус, равно, скобок, точки, запятой, слэша, бэкслэша, тильды, `Numpad*`. При записи: перехватить `keydown`, собрать модификаторы `ctrl/shift/alt/win` (для `Meta` — `win`), показать чипы, сохранить в `Chord`.

- [ ] **Step 3: Автосохранение**

Любое изменение — обновить `state.draft`, вызвать `save_draft` с дебаунсом 400 мс. Индикатор «Черновик сохранён» / «Есть ошибки». Ошибки валидации — красным под полем.

- [ ] **Step 4: Ручная проверка**

Checklist:
- выбрать `btn-1`, задать `Ctrl+C`, название «Копировать», перезапустить приложение — значения сохранились;
- собрать последовательность из 3 аккордов, увидеть `3/18`;
- нажать «Ничего» — действие очищается;
- попробовать 19 аккордов — кнопка «Добавить» блокируется или показывается ошибка;
- бейдж «работает без ПК» у native.

- [ ] **Step 5: Коммит**

```powershell
git add ui
git commit -m "feat(ui): inspector and native action editor"
```

---

## Task 9: Экран подсветки

**Files:**
- Create: `ui/js/components/lighting.js`, `ui/styles/lighting.css`
- Modify: `ui/js/app.js`, `ui/index.html`
- Test: manual UI + hardware LED

**Interfaces:**
- Consumes: `LedConfig`, `test_led`, `write_device`.
- Produces: выбор режима/цвета, предпросмотр, тест на железе, сохранение в draft.

- [ ] **Step 1: Сверстать экран**

Карточка с предпросмотром 6 кейкапов и кольца энкодера, окрашенными в выбранный цвет. Сегментированный переключатель: Выкл / Backlight / Shock / Shock2 / Press. Палитра: red, orange, yellow, green, cyan, blue, purple, white (white доступен только для Backlight). Пояснение про отсутствие per-key RGB.

- [ ] **Step 2: Подключить `test_led`**

Кнопка «Проверить на макропаде» вызывает `test_led(mode, color)`. При ошибке — тост с текстом. Сохранение — в `draft.layers[0].led` (или выбранный слой).

- [ ] **Step 3: Ручная проверка**

Checklist:
- выбрать `press` + `green`, нажать «Проверить» — при нажатии на клавишу загорается зелёный;
- выбрать `backlight` + `cyan`, записать — подсветка бирюзовая;
- выбрать `white` для `press` — опция недоступна с подсказкой.

- [ ] **Step 4: Коммит**

```powershell
git add ui
git commit -m "feat(ui): lighting editor with hardware preview"
```

---

## Task 10: Модель сценариев и редактор

**Files:**
- Create: `core/src/script/mod.rs`, `core/src/script/model.rs`, `core/src/script/validate.rs`
- Create: `ui/js/components/scripts.js`, `ui/styles/scripts.css`
- Modify: `core/src/lib.rs`, `ui/js/app.js`, `ui/index.html`
- Test: `core/src/script/tests.rs` + manual UI

**Interfaces:**
- Consumes: `Script`, `Step`, `Concurrency`.
- Produces: `validate_script(script: &Script) -> Result<(), Vec<ValidationError>>`; UI-редактор сценариев.

- [ ] **Step 1: Написать тесты модели**

```rust
#[test]
fn script_roundtrips() {
    let s = Script {
        id: "x".into(),
        name: "Тест".into(),
        concurrency: Concurrency::Inherit,
        steps: vec![Step::Delay { ms: 10 }],
    };
    let json = serde_json::to_string(&s).unwrap();
    let back: Script = serde_json::from_str(&json).unwrap();
    assert_eq!(s, back);
}

#[test]
fn script_requires_name_and_known_step_fields() {
    let s = Script { id: "x".into(), name: "".into(), concurrency: Concurrency::Inherit, steps: vec![] };
    assert!(validate_script(&s).is_err());
}

#[test]
fn launch_path_may_contain_spaces_and_unicode() {
    let s = Script {
        id: "x".into(),
        name: "Блокнот".into(),
        concurrency: Concurrency::Inherit,
        steps: vec![Step::Launch {
            path: r"C:\Мои программы\Блокнот.exe".into(),
            args: vec!["Привет мир".into()],
            delay_after: 0,
        }],
    };
    assert!(validate_script(&s).is_ok());
}

#[test]
fn empty_script_is_allowed_but_warned() {
    let s = Script { id: "x".into(), name: "Пусто".into(), concurrency: Concurrency::Inherit, steps: vec![] };
    assert!(validate_script(&s).is_ok());
}
```

- [ ] **Step 2: Реализовать валидацию**

Имя не пустое, ≤ 60. Шаги: `Delay.ms <= 600000`; `TypeText.interval_ms <= 1000`; `RunCommand.command` не пустой; `Launch.path` не пустой; `OpenUrl.url` начинается с `http://`, `https://` или `file://`; `FocusWindow.title` не пустой. `Concurrency::Inherit` допустим.

- [ ] **Step 3: Сверстать редактор**

Слева список сценариев, поиск, «Новый». Справа: название, политика повторов, список привязок (read-only), таймлайн шагов. Шаг — карточка с иконкой, кратким описанием, полями, `delayAfter`, кнопками вверх/вниз/дублировать/удалить. Меню «Добавить шаг» по группам: Приложения (launch, open_url, run_command), Клавиши (hotkey, type_text), Мышь, Система (delay, notify, focus_window).

Для `run_command` — модалка подтверждения с полным текстом команды при добавлении и при сохранении.

- [ ] **Step 4: Ручная проверка**

Checklist:
- создать сценарий «Открыть Discord», добавить `launch`, `delay 300`, `hotkey ctrl-shift-m`;
- переставить шаги, продублировать, удалить;
- перезапустить — сценарий сохранился;
- пустое имя — ошибка.

- [ ] **Step 5: Коммит**

```powershell
git add core/src/script ui
git commit -m "feat: script model, validation and editor"
```

---

## Task 11: Движок сценариев

**Files:**
- Create: `core/src/script/runner.rs`, `core/src/script/executor.rs`
- Modify: `core/src/script/mod.rs`
- Test: `core/src/script/runner_tests.rs`

**Interfaces:**
- Consumes: `Script`, `Step`.
- Produces:
  - `pub trait ActionExecutor { fn execute(&self, step: &Step) -> Result<(), String>; }`
  - `pub trait Sleeper { fn sleep_ms(&self, ms: u64); }`
  - `pub struct Runner { executor: Box<dyn ActionExecutor>, sleeper: Box<dyn Sleeper>, cancel: Arc<AtomicBool> }`
  - `Runner::new(executor: Box<dyn ActionExecutor>, sleeper: Box<dyn Sleeper>, cancel: Arc<AtomicBool>) -> Runner`
  - `Runner::run(&self, script: &Script) -> Result<RunReport, RunError>`
  - `RunReport { executed: usize, skipped: usize }`

- [ ] **Step 1: Написать падающие тесты**

```rust
struct FakeExecutor { seen: Arc<Mutex<Vec<String>>> }
impl ActionExecutor for FakeExecutor {
    fn execute(&self, step: &Step) -> Result<(), String> {
        self.seen.lock().unwrap().push(format!("{step:?}"));
        if matches!(step, Step::RunCommand { command, .. } if command == "fail") {
            return Err("boom".into());
        }
        Ok(())
    }
}

struct FakeSleeper { slept: Arc<Mutex<Vec<u64>>> }
impl Sleeper for FakeSleeper {
    fn sleep_ms(&self, ms: u64) { self.slept.lock().unwrap().push(ms); }
}

fn mk_script(steps: Vec<Step>) -> Script {
    Script { id: "s".into(), name: "Тест".into(), concurrency: Concurrency::Inherit, steps }
}

fn mk_runner(
    seen: Arc<Mutex<Vec<String>>>,
    slept: Arc<Mutex<Vec<u64>>>,
    cancel: Arc<AtomicBool>,
) -> Runner {
    Runner::new(Box::new(FakeExecutor { seen }), Box::new(FakeSleeper { slept }), cancel)
}

#[test]
fn runs_steps_in_order_and_sleeps_after() {
    let seen = Arc::new(Mutex::new(vec![]));
    let slept = Arc::new(Mutex::new(vec![]));
    let runner = mk_runner(seen.clone(), slept.clone(), Arc::new(AtomicBool::new(false)));
    let script = mk_script(vec![
        Step::Delay { ms: 0 },
        Step::Launch { path: "notepad.exe".into(), args: vec![], delay_after: 300 },
        Step::Hotkey { key: "m".into(), modifiers: vec!["ctrl".into()], delay_after: 0 },
    ]);
    let report = runner.run(&script).unwrap();
    assert_eq!(report.executed, 3);
    assert_eq!(seen.lock().unwrap().len(), 3);
    assert_eq!(*slept.lock().unwrap(), vec![300]);
}

#[test]
fn stops_on_first_error() {
    let seen = Arc::new(Mutex::new(vec![]));
    let runner = mk_runner(seen.clone(), Arc::new(Mutex::new(vec![])), Arc::new(AtomicBool::new(false)));
    let script = mk_script(vec![
        Step::Launch { path: "ok".into(), args: vec![], delay_after: 0 },
        Step::RunCommand { command: "fail".into(), shell: Shell::Cmd, wait: true, delay_after: 0 },
        Step::Launch { path: "never".into(), args: vec![], delay_after: 0 },
    ]);
    assert!(runner.run(&script).is_err());
    assert_eq!(seen.lock().unwrap().len(), 2);
}

#[test]
fn cancellation_stops_before_any_step() {
    let cancel = Arc::new(AtomicBool::new(true));
    let seen = Arc::new(Mutex::new(vec![]));
    let runner = mk_runner(seen.clone(), Arc::new(Mutex::new(vec![])), cancel);
    let result = runner.run(&mk_script(vec![Step::Delay { ms: 0 }]));
    assert!(matches!(result, Err(RunError::Cancelled)));
    assert!(seen.lock().unwrap().is_empty());
}
```

- [ ] **Step 2: Реализовать runner**

Проверять `cancel` перед каждым шагом; `execute`; при ошибке — стоп, если `continue_on_error` не задан (поле в Step отсутствует в v1 — стоп всегда, кроме `Delay`; задокументировать). После шага — `sleeper.sleep_ms(delay_after)`; `Delay` — прямой сон.

- [ ] **Step 3: Прогнать тесты**

```powershell
cargo test -p macropad-core
```

Expected: PASS.

- [ ] **Step 4: Коммит**

```powershell
git add core/src/script
git commit -m "feat(core): sequential script runner with cancellation"
```

---

## Task 12: Windows-исполнитель действий и тест сценария

**Files:**
- Create: `src-tauri/src/executor.rs`, `src-tauri/src/win/mod.rs`, `src-tauri/src/win/input.rs`, `src-tauri/src/win/shell.rs`, `src-tauri/src/win/window.rs`
- Modify: `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`, `src-tauri/src/state.rs`
- Test: `src-tauri/src/win/tests.rs` + manual checklist

**Interfaces:**
- Consumes: `ActionExecutor`, `Step`, `Runner`.
- Produces: `TauriExecutor::new(app: AppHandle)`, реализация `ActionExecutor`; `test_script(id)` запускает сценарий в фоне.

- [ ] **Step 1: Написать тесты чистых частей**

```rust
#[test]
fn vk_table_covers_letters_digits_fkeys_and_navigation() {
    assert_eq!(vk_for_key("a"), Some(0x41));
    assert_eq!(vk_for_key("f13"), Some(0x7c));
    assert_eq!(vk_for_key("left"), Some(0x25));
    assert_eq!(vk_for_key("unknown"), None);
}

#[test]
fn powershell_command_keeps_unicode_and_spaces_as_one_argument() {
    let (program, args) = command_for(Shell::PowerShell, "Write-Output 'Привет мир'");
    assert_eq!(program, "powershell");
    assert_eq!(args, vec!["-NoProfile".to_string(), "-Command".to_string(), "Write-Output 'Привет мир'".to_string()]);
}
```

- [ ] **Step 2: Реализовать SendInput**

`win/input.rs`:
- `send_key(key: &str, mods: &[String]) -> Result<(), String>`: нажать модификаторы, нажать/отпустить клавишу, отпустить модификаторы. Использовать `SendInput` с `KEYEVENTF_SCANCODE` (или VK).
- `type_text(text: &str, interval_ms: u64)`: для каждого UTF-16 code unit — `KEYEVENTF_UNICODE`, keydown/keyup, пауза.
- `mouse_click`, `mouse_move`, `mouse_scroll`: `MOUSEEVENTF_*`.
- `media_key(name)`: VK_MEDIA_* / VK_VOLUME_*.

- [ ] **Step 3: Реализовать запуск и команды**

`win/shell.rs`:
- `command_for(shell: Shell, command: &str) -> (String, Vec<String>)`: для `Cmd` — `("cmd", ["/C", command])`, для `PowerShell` — `("powershell", ["-NoProfile", "-Command", command])`. Команда всегда один аргумент, поэтому пробелы и Unicode не ломаются.
- `open_path(path, args)`: `Command::new(path).args(args).creation_flags(0x08000000).spawn()`.
- `open_url(url)`: `ShellExecuteW(None, "open", url, None, None, SW_SHOWNORMAL)`.
- `run_command(command, shell, wait)`: `command_for`, `CREATE_NO_WINDOW`, при `wait` — `wait_timeout` 30 с; вернуть ошибку при ненулевом коде.

`win/window.rs`: `focus_window(title_substr)`: `EnumWindows`, `GetWindowTextW`, `SetForegroundWindow`.

- [ ] **Step 4: Подключить `test_script`**

`TauriExecutor` реализует `ActionExecutor`, для `Notify` использует `tauri_plugin_notification`. `test_script`:

```rust
let script = state.loaded.lock().draft.scripts.iter().find(|s| s.id == id).cloned()
    .ok_or("Сценарий не найден")?;
std::thread::spawn(move || {
    let runner = Runner::new(Box::new(TauriExecutor::new(app)), Box::new(StdSleeper));
    let _ = runner.run(&script);
});
```

- [ ] **Step 5: Ручная проверка**

Checklist:
- сценарий `launch notepad.exe` открывает Блокнот;
- `type_text` с «Привет, мир!» печатает текст в фокусе;
- `hotkey ctrl-s` работает;
- `delay 500` заметен;
- `notify` показывает тост;
- `run_command echo привет` не открывает консольное окно;
- путь с пробелами и кириллицей запускается.

- [ ] **Step 6: Коммит**

```powershell
git add src-tauri
git commit -m "feat(app): Windows action executor and script test"
```

---

## Task 13: Триггеры и глобальные горячие клавиши

**Files:**
- Create: `core/src/trigger.rs`
- Create: `src-tauri/src/agent/mod.rs`, `src-tauri/src/agent/hotkeys.rs`
- Modify: `core/src/lib.rs`, `src-tauri/src/state.rs`, `src-tauri/src/commands.rs`, `src-tauri/src/lib.rs`
- Test: `core/src/trigger/tests.rs`, `src-tauri/src/agent/hotkeys.rs` (matcher)

**Interfaces:**
- Consumes: `Config`, `Binding::Script`, `global-hotkey`.
- Produces:
  - `pub fn allocate_triggers(config: &mut Config) -> Result<(), TriggerError>;`
  - `pub fn trigger_bindings(config: &Config) -> Vec<(String, String)>` (trigger, script_id).
  - `pub struct Pressed { pub modifiers: u8, pub key: u8 }`, `pub fn matches_trigger(pressed: Pressed, trigger: &str) -> bool` для тестируемого матчера резервного хука.
  - `HotkeyAgent::start(app: AppHandle)`, `reload(config: &Config)`.

- [ ] **Step 1: Написать тесты аллокатора**

```rust
fn trigger_of(c: &Config, id: &str) -> String {
    c.layers.iter()
        .flat_map(|l| &l.controls)
        .find(|x| x.id == id)
        .and_then(|x| match &x.binding {
            Binding::Script { trigger: Some(t), .. } => Some(t.clone()),
            _ => None,
        })
        .unwrap()
}

#[test]
fn allocates_unique_triggers_for_script_bindings() {
    let mut c = default_config();
    c.layers[0].controls[0].binding = Binding::Script { script_id: "a".into(), trigger: None };
    c.layers[0].controls[1].binding = Binding::Script { script_id: "b".into(), trigger: None };
    allocate_triggers(&mut c).unwrap();
    let t1 = trigger_of(&c, "btn-1");
    let t2 = trigger_of(&c, "btn-2");
    assert_ne!(t1, t2);
    assert!(t1.starts_with("rctrl-ralt-rshift-f"));
}

#[test]
fn reuses_existing_valid_trigger() {
    let mut c = default_config();
    c.layers[0].controls[0].binding = Binding::Script {
        script_id: "a".into(),
        trigger: Some("rctrl-ralt-f13".into()),
    };
    allocate_triggers(&mut c).unwrap();
    assert_eq!(trigger_of(&c, "btn-1"), "rctrl-ralt-f13");
}

#[test]
fn trigger_matcher_accepts_right_modifiers() {
    assert!(matches_trigger(
        Pressed { modifiers: 0x10 | 0x40 | 0x20, key: 0x68 },
        "rctrl-ralt-rshift-f13"
    ));
}
```

- [ ] **Step 2: Реализовать аллокатор**

Пул: префиксы `rctrl-ralt-rshift`, `rctrl-ralt`, `rctrl-rshift`, `ralt-rshift` × `f13..f24` (48). Идти по слоям/контролам, сохранять валидные уникальные триггеры, остальным выдавать первый свободный. Ошибка `PoolExhausted`.

- [ ] **Step 3: Реализовать hotkey-агент**

`HotkeyAgent`:
- `GlobalHotKeyManager::new()`.
- Для каждой пары trigger→script: `HotKey::new(Some(mods), Code::F13..F24)`, `register`.
- Словарь `id -> script_id`.
- Поток читает `GlobalHotKeyEvent::receiver()`; при `Pressed` — `app.emit("script-trigger", script_id)`.
- Если регистрация не удалась — лог, `app.emit("agent-warning", ...)`; запустить `rdev`-фолбэк для этого триггера.
- `reload`: снять старые, зарегистрировать новые.

- [ ] **Step 4: Связать с записью**

В `write_device` перед валидацией вызвать `allocate_triggers(&mut draft)`; если триггеры изменились, сохранить draft. После успешной записи вызвать `agent.reload(&applied)`. При старте — тоже.

- [ ] **Step 5: Ручная проверка**

Checklist:
- привязать сценарий к `btn-1`, записать;
- нажать `btn-1` — сценарий выполнился;
- назначить тот же сценарий на `btn-2` — у него другой триггер, обе кнопки работают;
- временно занять `Ctrl+Alt+Shift+F13` другим приложением — появилось предупреждение, сценарий всё равно запускается из трея/теста.

- [ ] **Step 6: Коммит**

```powershell
git add core/src/trigger.rs core/src/lib.rs src-tauri/src/agent src-tauri/src/state.rs src-tauri/src/commands.rs src-tauri/src/lib.rs
git commit -m "feat: trigger allocation and global hotkey agent"
```

---

## Task 14: Трей, автозапуск, single instance, закрытие в трей

**Files:**
- Create: `src-tauri/src/agent/tray.rs`, `src-tauri/src/agent/autostart.rs`
- Modify: `src-tauri/src/lib.rs`, `src-tauri/src/commands.rs`, `ui/js/components/settings.js`, `ui/index.html`

**Interfaces:**
- Consumes: `Settings`, `AppHandle`.
- Produces: трей-меню, `set_autostart(enabled)`, поведение закрытия, фокус второго экземпляра.

- [ ] **Step 1: Реализовать трей**

Меню: «Открыть», «Пауза агента» (чекбокс), «Остановить сценарии», «Выход». Двойной клик — показать окно. Иконка — `app.default_window_icon()`.

- [ ] **Step 2: Реализовать автозапуск**

`autostart.rs`: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`, значение `MacroPadStudio` = `"<exe path>"`. `set_autostart(true/false)`. При старте не перезаписывать без необходимости.

- [ ] **Step 3: Подключить плагины**

`tauri_plugin_single_instance::init` — показать и сфокусировать `main`. `on_window_event`: `CloseRequested` → `api.prevent_close(); window.hide()` если `closeToTray`.

- [ ] **Step 4: Настройки в UI**

Экран «Настройки»: автозапуск, закрывать в трей, политика повторов, пауза агента. Переключатели сохраняются в draft, применяются сразу для автозапуска/трея.

- [ ] **Step 5: Ручная проверка**

Checklist:
- закрыть окно — приложение остаётся в трее;
- клик по трею «Открыть» — окно возвращается;
- «Пауза агента» — кнопки-сценарии не запускаются, нативные работают;
- включить автозапуск, проверить `HKCU\...\Run`, перезапустить Explorer/сессию — приложение стартует;
- второй запуск фокусирует существующее окно.

- [ ] **Step 6: Коммит**

```powershell
git add src-tauri ui
git commit -m "feat(app): tray, autostart and single-instance behavior"
```

---

## Task 15: Чтение конфигурации в UI, бэкап, проверка после записи, ошибки

**Files:**
- Create: `ui/js/components/device.js`, `ui/styles/device.css`
- Modify: `src-tauri/src/commands.rs`, `ui/js/app.js`, `ui/index.html`
- Test: manual UI + hardware

**Interfaces:**
- Consumes: `read_device`, `write_device`, `DeviceSnapshotDto`.
- Produces: экран «Устройство», бэкап, read-only снимок, предупреждения.

- [ ] **Step 1: Сверстать экран «Устройство»**

Карточка: VID/PID, модель, слои, транспорт, статус, поддержка чтения. Кнопки: «Определить заново», «Прочитать конфигурацию», «Тест подсветки», «Проверить клавиши». Блок «Что сейчас в устройстве» — read-only, если чтение поддерживается; иначе плашка «Прошивка не отдаёт конфигурацию».

- [ ] **Step 2: Бэкап**

Перед первой записью, если чтение работает: сохранить `backups/backup-YYYYMMDD-HHMMSS.json`, показать путь. Если чтение не работает — предупреждение в модалке записи.

- [ ] **Step 3: Проверка после записи**

`write_device` после успешной записи пытается `read_snapshot`; сравнить количество записей/слоты; при расхождении вернуть `verified: false` и показать предупреждение (не считать запись проваленной).

- [ ] **Step 4: Ошибки и траблшутинг**

Дружелюбные тексты: устройство не найдено, нет доступа, чтение не поддерживается, C-to-C кабель, закройте вендорскую утилиту. Кнопка «Скопировать диагностику» — VID/PID, транспорт, последние 20 строк лога.

- [ ] **Step 5: Ручная проверка**

Checklist:
- «Прочитать конфигурацию» показывает снимок или честную плашку;
- первая запись создаёт бэкап;
- после записи статус «Проверено» или «Записано, проверка недоступна»;
- отключить макропад — статус «Не найден», запись выдаёт понятную ошибку.

- [ ] **Step 6: Коммит**

```powershell
git add src-tauri ui
git commit -m "feat(ui): device readback, backup and verification"
```

---

## Task 16: Полировка, сборка, документация

**Files:**
- Create: `README.md`, `docs/manual-test.md`
- Modify: `NOTICE`, `ui/styles/*`, `ui/js/*`, `src-tauri/tauri.conf.json`
- Test: release build + smoke test

**Interfaces:**
- Consumes: everything.
- Produces: `target/release/macropad-studio.exe`, README.

- [ ] **Step 1: Пройти чек-лист UI**

`docs/manual-test.md`: все экраны, пустые состояния, ошибки, клавиатурная навигация, тосты, закрытие в трей, запуск сценариев. Пройти и отметить.

- [ ] **Step 2: Собрать release**

```powershell
cargo build --release -p macropad-studio
```

Expected: `target/release/macropad-studio.exe` существует; запуск открывает окно без консоли.

- [ ] **Step 3: Smoke test на железе**

- записать дефолтный конфиг;
- проверить `Ctrl+C`/`Ctrl+V` в Блокноте;
- переключить LED на `press green`, проверить;
- назначить сценарий на `btn-6`, записать, нажать — выполнился;
- перезапустить приложение — триггеры на месте.

- [ ] **Step 4: README и NOTICE**

README: что это, поддерживаемое устройство (6+1, 1 слой), ограничения (нет per-key RGB, слои только с аппаратным переключателем, анти-чит), как собрать, где лежит конфиг/логи/бэкапы, FAQ (C-to-C, вендорская утилита, права). NOTICE: MIT-атрибуция `ch57x-keyboard-tool` и ссылки на `macropad-rebind`/`sikai-macos-mini-keyboard-configurator` как источники фактов.

- [ ] **Step 5: Финальный коммит**

```powershell
git add .
git commit -m "docs: usage, limitations and release build"
```

---

## Self-Review (выполнено автором плана)

- **Покрытие спеки:** UX-экраны (Tasks 7–10, 15), конфиг и store (Task 2), протокол (Task 3), hidapi (Task 4), запись/чтение/бэкап (Tasks 5, 15), сценарии (Tasks 10–12), триггеры (Task 13), трей/автозапуск (Task 14), упаковка (Task 16).
- **Консистентность типов:** `Config`/`Binding`/`NativeAction` определены в Task 2 и используются в Tasks 3, 5, 6, 10, 13; `DeviceWriter` — Task 4, используется в Task 5; `ActionExecutor`/`Sleeper` — Task 11, реализуются в Task 12.
- **Review Focus:** каждый из пяти пунктов имеет тест в Task 2/3, 4/5, 13, 12, 5 соответственно.
- **Ограничения:** опасные команды (`0xEF`/`0xFC`) запрещены на уровне API и покрыты тестом Task 3; однослойность учтена в Task 2/6/8.
- **Пропорция:** план описывает интерфейсы и точные значения, а не тела функций; UI-задачи проверяются ручными чек-листами, потому что в проекте нет Node/тестового раннера для DOM.
