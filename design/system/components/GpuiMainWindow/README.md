# GpuiMainWindow

`MacMainWindow` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacMainWindow` for what it shows and what each prop does.

The window draws no traffic lights: its title bar ends with the window's own buttons (`GpuiTitleBar`), and `inactive` greys those buttons. Its corners are the 8-pixel corners Windows 11 gives a window (`radius-gpui-window`), which the app also draws on Linux. The window displays `GpuiSidePane` beside the content when the caller supplies it.

**In the code:** Windows and Linux: `GpuiMainWindow` (`apps/bae-gpui/src/gpui_main_window.rs`).
