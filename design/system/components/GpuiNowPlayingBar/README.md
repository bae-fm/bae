# GpuiNowPlayingBar

`MacNowPlayingBar` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacNowPlayingBar` for what it shows and what each prop does.

**In the code:** Windows and Linux: `GpuiNowPlayingBar` (`apps/bae-gpui/now-playing/src/now_playing_bar.rs`), with `GpuiNowPlayingBarContainer` reading the stores for it.
