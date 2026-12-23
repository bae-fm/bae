# GpuiAlbumTile

`MacAlbumTile` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacAlbumTile` for what it shows and what each prop does.

It has one state the Mac tile lacks. `focused`: while the options button has keyboard focus, the tile draws the button with the focus ring, without `hover`, so that the focused control is visible.

Without `hover` or `focused` the options button draws nothing and keeps its place at the cover's corner, so that a press on the rest of the cover opens the album.

**In the code:** Windows and Linux: `GpuiAlbumTile` (`apps/bae-gpui/album-grid/src/tile.rs`).
