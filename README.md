# gpui_glass_ui

Windows 11 DWM Acrylic glass surfaces, frameless window helpers, and translucent GPUI UI components.

## Included

- Windows 11 DWM Acrylic backdrop sync, frameless/tray-only window helpers, and multi-monitor positioning (`dwm`, `window`)
- Side-aware Left/Right modifier inspection and global keyboard hook (`hotkey_hook`)
- Glass themes (`Dark`, `Light`, `System`), color/tint styles, and subtle background patterns (`style`)
- System and editor font discovery/registration (`fonts`)
- Reusable glass components: titlebar, buttons, tabs, cards, toggles, checkboxes, sliders, text input, color picker, keybind rows, and icons (`components`)

## Usage

Add as a sibling path dependency in `Cargo.toml`:

```toml
[dependencies]
gpui = { package = "gpui-pre", version = "=0.3.14" }
gpui_glass_ui = { path = "../gpui_glass_ui" }
```

Use `default-features = false` if you want to disable `serde` derives on style types.

## Requirements & Tests

Requires Windows 11 and a Rust toolchain supporting the 2024 edition. Run tests with:

```powershell
cargo test
```

## License

Licensed under the [MIT License](LICENSE).
