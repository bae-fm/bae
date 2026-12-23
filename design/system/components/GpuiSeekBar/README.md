# GpuiSeekBar

`MacSeekBar` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacSeekBar` for what it shows and what each prop does.

macOS draws this control; the Windows and Linux app draws the same picture of it itself.

**In the code:** Windows and Linux: `GpuiSeekBar` (`apps/bae-gpui/components/src/seek_bar.rs`).
