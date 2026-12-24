# GpuiWelcomeWindow

The welcome window frames the welcome screens and shows the caption buttons at the top right. A setup screen's window keeps its size, so Maximize is off. `resizable` draws the window while a library loads, with Maximize on. `GpuiMenuBar` is under the caption. `menuBar={false}` draws the window without it, as before bae's library host has started: a start-up failure and a launch notice. Read `MacWelcomeWindow` for the shared props.

**In the code:** Windows and Linux: `GpuiWelcomeWindow` (`apps/bae-gpui/welcome-screen/src/gpui_welcome_window.rs`).
