# GpuiAlbumGrid

`MacAlbumGrid` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacAlbumGrid` for what it shows and what each prop does.

At a place whose album the list hasn't read, a still square stands where the cover goes.

`scrollThumb` draws the scroll bar's thumb, which the grid shows at its trailing edge while the pointer is over it: its value is the thumb's height in points, for a grid at its top.

**In the code:** Windows and Linux: `GpuiAlbumGrid` (`apps/bae-gpui/album-grid/src/grid.rs`).
