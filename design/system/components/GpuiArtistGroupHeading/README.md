# GpuiArtistGroupHeading

`MacArtistGroupHeading` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacArtistGroupHeading` for what it shows and what each prop does.

**In the code:** Windows and Linux: `GpuiArtistGroupHeading` (`apps/bae-gpui/album-grid/src/artist_group_heading.rs`), which `GpuiAlbumGrid` draws when grouped.
