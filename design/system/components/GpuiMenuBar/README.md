# GpuiMenuBar

The menu bar the Windows and Linux app draws in the main window, under the title bar: *bae*, *File*, *Edit*, *View*, *Playback*, *Window* and *Help*, each opening a `GpuiMenu` under it. macOS shows bae's menus in the system's menu bar, so no Mac component draws one.

| Prop | |
|---|---|
| `open` | The title whose menu is open, which has the hover fill. |

**In the code:** Windows and Linux: `GpuiMenuBar` (`apps/bae-gpui/src/menu_bar.rs`).
