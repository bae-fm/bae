# GpuiTitleBar

`MacTitleBar` as the Windows and Linux app draws it, with the same props and the same states. Its text is in Inter (`--font-gpui`), and each glyph is the Material Symbol that stands for the Mac's SF Symbol, in a box `icon-gpui-scale` times the Mac glyph's size, so it looks as large. Read `MacTitleBar` for what it shows and what each prop does.

The title bar draws no traffic lights at its start, so its content starts at the window's edge inset. The window's own Minimize, Maximize and Close buttons end it at the right, as icon buttons, where Windows and most Linux desktops place them. `inactive` draws them in tertiary text, as Windows greys them while the window is not active; `GpuiMainWindow` passes it.

The title bar keeps the section tabs centred and narrows the search field where the window is short of room. The narrowed field leaves room for the Activity button at its widest, so it keeps its width as the button comes and goes.

**In the code:** Windows and Linux: `GpuiTitleBar` (`apps/bae-gpui/src/title_bar.rs`, and `apps/bae-gpui/component-shots/src/gpui_title_bar.rs` for the shots).
