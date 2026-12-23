# GpuiReleasePicker

`MacReleasePicker` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacReleasePicker` for what it shows and what each prop does.

**In the code:** Windows and Linux: `GpuiReleasePicker` in
`apps/bae-gpui/album-page/src/release_picker.rs`.
