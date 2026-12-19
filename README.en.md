# MacroPad Studio

[Русский](README.md) · **English**

A modern Windows desktop app for the **`1189:8840`** macropad — 6 keys + 1 encoder. Built with Rust and Tauri, local-first, no drivers, no cloud.

![Keys screen](docs/screenshots/keys.png)

## What it does

- Maps all 6 keys and **all three encoder zones** — turn left, press, turn right — to a key, shortcut, sequence of up to 18 presses, media key, mouse action, nothing, or a full script.
- Keys and modifiers are chosen **manually** from a grouped list; there is no key-recording mode.
- Per-device LED modes and colors that the firmware actually supports.
- Scripts can launch apps, open URLs, run commands, send hotkeys, type Unicode text, add delays, move/click/scroll the mouse, control media, show notifications, and focus windows.
- **Hybrid runtime:** simple actions live in the pad and work without the app; rich scripts run from the tray agent.
- **Virtual layers:** up to 3 action sets on one macropad. Switch layers from the app or with any key/encoder assigned the Layer action; each layer can have its own LED color.
- **No background HID polling:** the main keyboard is untouched until you explicitly press Check, Read, or Write.
- Reads the current configuration, backs it up before writing, and verifies the written content afterwards.
- Dark and soft-neumorphic light themes, a custom window title bar, tray, autostart, and single-instance behavior.
- Local JSON profiles. No telemetry.

## Supported device

| | |
|---|---|
| USB | `1189:8840` (Trisat / CH57x) |
| Layout | 6 keys + 1 encoder |
| Layers | **1 hardware layer + up to 3 virtual layers**; the 6+1 model has no case switch, so virtual layers are switched by the app |
| Lighting | whole device: `off / backlight / shock / shock2 / press`, 7 colors + white |
| Firmware | configuration is written over vendor HID; no driver needed |

**Not possible on this hardware:** per-key RGB. The firmware cannot address a color per key; this is a device limitation, not a missing feature in the app.

## Virtual layers

The 6+1 model has no hardware layer switch, so extra layers are implemented in the app:

1. On the **Keys** screen press **+ Layer** (up to 3 layers) and configure each layer's actions.
2. Assign any key or encoder the **Layer** action: next, previous, or a specific layer.
3. Press **Write**. The pad stores nine fixed service triggers (`rctrl-ralt-rshift-f13 … f21`); the agent maps each trigger to the active layer's action. A switch from the app (**Make active**) or from the pad also applies that layer's LED color.

Virtual layers require the app/agent to be running; a single regular layer keeps working directly from the pad firmware without the app. Pressing **Stop** or pausing the agent also disables layer actions until resumed.

## Build and run

Requires Rust 1.100+ with the MSVC toolchain, and WebView2 (normally installed on Windows 10/11). Node.js is not needed.

```powershell
cargo run -p macropad-studio
```

Release build:

```powershell
cargo build --release -p macropad-studio
.\target\release\macropad-studio.exe
```

## How scripts work

A button assigned to a script is flashed with a service shortcut:

```
Ctrl + Alt + Shift + F13 … F24
```

The agent registers these shortcuts globally and runs the matching script. The pool has 48 combinations (4 modifier sets × 12 keys), enough for all 9 controls.

- If the app is not running, script buttons do nothing; native actions in a single regular layer keep working. Virtual layers also require the agent.
- If another app owns the chord, a warning is shown and the script can still be run with **Test**.
- Global hotkeys and `SendInput` may be blocked by anti-cheat software. This is a Windows limitation.

## Data and backups

```
%APPDATA%\MacroPadStudio\
├─ applied.json      # what is written to the pad; the agent reads it
├─ draft.json        # current draft, autosaved
├─ backups\          # JSON snapshots taken before writes
└─ logs\             # app.log.YYYY-MM-DD
```

Before writing, the app tries to read the current layers and save a backup. If the firmware does not support readback, writing still works but no backup is created; the UI warns. After writing, the app reads the slots back and compares the content with what should have been written.

If `applied.json` or `draft.json` is corrupted, it is renamed to `*.corrupt-<timestamp>.json`, defaults are loaded, and the UI shows a warning — startup is not blocked.

## Limitations

- Windows 10/11 x64 only.
- One hardware layer on the 6+1 model; virtual layers (up to 3) work only while the app is running.
- No per-key RGB.
- No guarantee in anti-cheat games.
- Scripts are linear: no conditions, loops, or variables.
- Unofficial project. Use at your own risk. Dangerous firmware commands (`0xEF`, `0xFC`) are never sent.

## License

MIT. See [LICENSE](LICENSE). Protocol and HID-table attribution is in [NOTICE](NOTICE).

This project is not affiliated with SIKAI CASE, Trisat, or the chip vendor.
