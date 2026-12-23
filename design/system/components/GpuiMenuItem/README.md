# GpuiMenuItem

`MacMenuItem` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacMenuItem` for what it shows and what each prop does. `shortcut` shows the keys that do the same at the line's end, as the menu bar's menus do; macOS's menu bar shows its own.

macOS draws this control; the Windows and Linux app draws the same picture of it itself.

**In the code:** Windows and Linux: `apps/bae-gpui/bae-kit-views/src/menu_line.rs`.
