# GpuiAlert

The app centres an opaque panel over the window. Short titles and messages centre under the Windows and Linux app icon. Longer text, error details and the checkbox align on the left.

The panel stays inside the window. When the window leaves too little height, the box of causes gives up height first, down to one line, and then the message does. Both scroll, and the icon, title, checkbox and buttons stay in place.

List the default action first and Cancel last. Two buttons share a row with the default on the right. Three buttons or a pair with a long label stack with the default first. Use `size="alert"` on the buttons. Use `kind="primary"` for the default or `destructive` for an action that causes loss.

Set `spinner` to show a spinner under the words while the app is still doing what the title says.

Use `details` to show the causes of an error with a Copy button, or `suppress` to label a checkbox that stops the alert asking again. Set `suppressOn` to check the box.

When a sheet opens an alert, set `dimmed` on the sheet and `overSheet` on the alert. The window keeps its original dimming. Set `undimmed` on an alert that is all its window shows, as the update and launch notices are.

**In the code:** Windows and Linux: `apps/bae-gpui/bae-kit-views/src/alert.rs`.
