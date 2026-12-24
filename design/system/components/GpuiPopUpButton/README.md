# GpuiPopUpButton

The button shows the current value beside two chevrons. The save panel uses the `native` variant, which fills the button with the control colour. The app draws both variants with Material Symbols Rounded.

Set `open` to show the choices in `items`. The menu aligns the current choice with the button. Use `chosen` when the item and value use different words and `highlighted` for the item under the pointer. Use `menuInside` or `menuTop` to keep the menu inside the window, with `menuRight` to put its right edge where the app does.

**In the code:** Windows and Linux: `apps/bae-gpui/bae-kit-views/src/pop_up_button.rs`.
