# Cloudreve Universal Icons

This directory contains application icons for all platforms.

## Required Icons

- `32x32.png` - Small icon (taskbar, list view)
- `128x128.png` - Medium icon (app launcher, desktop)
- `128x128@2x.png` - Retina display icon
- `icon.ico` - Windows icon (multi-resolution ICO)
- `icon.icns` - macOS icon set
- `Square*.png` - Android adaptive icons (various sizes)

## How to Generate

Use Tauri's icon generator:
```bash
cd apps/desktop/src-tauri
cargo tauri icon /path/to/source-icon.png
```

The source icon should be a 1024x1024 PNG with transparent background.
