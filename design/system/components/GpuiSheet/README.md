# GpuiSheet

A sheet centres a task over its window. With `overlay`, the app dims the window behind the sheet, including the title bar. For a second sheet, set `dimmed` on the first and `nested` on the second so the window keeps its original dimming.

A regular sheet shows the title, an optional `message`, the content and a `GpuiSheetFooter`. A sheet with a fixed `height` gives its content the full panel. Cancel returns to the previous step or closes the first step.

**In the code:** Windows and Linux: `apps/bae-gpui/components/src/sheet.rs`.
