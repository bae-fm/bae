# GpuiSidePause

`MacSidePause` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Its dialog is named by its title, which Windows and Linux screen readers announce; the Mac's card is an unnamed group. Read `MacSidePause` for what it shows and what each prop does.

**In the code:** Windows and Linux: `apps/bae-gpui/bae-kit-views/src/side_pause.rs`.
