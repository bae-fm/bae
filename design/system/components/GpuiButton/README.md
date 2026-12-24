# GpuiButton

`MacButton` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacButton` for what it shows and what each prop does. `focused` is the Windows and Linux app's alone: it draws the ring around a button that the keyboard's focus is on.

macOS draws this control; the Windows and Linux app draws the same picture of it itself.

**In the code:** Windows and Linux alert actions: `apps/bae-gpui/bae-kit-views/src/button.rs`.
