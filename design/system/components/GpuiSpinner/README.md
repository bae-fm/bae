# GpuiSpinner

`MacSpinner` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacSpinner` for what it shows and what each prop does.

The app draws the spinner itself, with the Mac's spokes. The spokes turn steadily, once in 800 ms, where the Mac's turn a spoke at a time. With reduced motion they turn a spoke at a time, once in 2.4 s.

**In the code:** Windows and Linux use `GpuiSpinner` in `apps/bae-gpui/bae-kit-views/src/spinner.rs`.
