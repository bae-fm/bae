# GpuiLibraryHeading

`MacLibraryHeading` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacLibraryHeading` for what it shows and what each prop does.

The view's name has no letter spacing, which GPUI's text doesn't offer.

**In the code:** Windows and Linux: `GpuiLibraryHeading` (`apps/bae-gpui/album-grid/src/library_heading.rs`).
