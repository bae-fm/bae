# GpuiSortPill

`MacSortPill` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacSortPill` for what it shows and what each prop does.

The direction arrow takes its own box at the Material Symbol's size, not the narrow frame SwiftUI lays the Mac's arrow out in, so the pill is a little wider.

**In the code:** Windows and Linux: none yet.
