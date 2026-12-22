# GpuiNotice

`MacNotice` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacNotice` for what it shows and what each prop does.

Its status glyph is the Material Symbol in a circle, sized by `icon-gpui-circle-scale` to match the SF Symbol circle macOS draws.

**In the code:** Windows and Linux: `apps/bae-gpui/bae-kit-views/src/notice.rs`.
