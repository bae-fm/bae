# GpuiMenu

`MacMenu` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacMenu` for what it shows and what each prop does.

macOS draws this control; the Windows and Linux app draws the same picture of it itself.

The app draws a menu inside its window. A menu taller than the window stays `space-inline` from the window's top and bottom and scrolls its lines, so it can show part of a line at its foot.

**In the code:** Windows and Linux: `apps/bae-gpui/bae-kit-views/src/menu_view.rs`.
