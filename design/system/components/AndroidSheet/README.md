# AndroidSheet

A bottom sheet over its screen, for something secondary to the screen that asks for no decision: the queue, the full player, the Play on picker, the Activity sheet, a library's details. `title` names it. It is as tall as what it holds, as Material's modal sheet is, up to near the top of the screen; `top` pins a tall one, such as the queue or the full player, to a height of its own. Swiping down or tapping outside closes it, so it has no Close button. The sheet opens in a window of its own, as Material's modal sheet does, so TalkBack reads it before the screen behind it. TalkBack names the visible bar at the top "Drag handle". A decision (a confirmation, a choice that has to be made) is an `AndroidDialog`, and a whole task with fields is its own screen. **On iOS** (not built yet) the same content is a sheet too, at its medium height for details and the queue, full height for a task; there a sheet also holds forms, with Cancel and Done at its top. **On macOS** it is a popover for details hanging off what they describe, or a sheet on the window for a task.

`note`: one sentence of secondary text under the title, such as who rated an album on the Rate sheet, or which device holds a release on the Not on this device sheet.

`AndroidSheet` and the full player use the same sheet window over Material's `ModalBottomSheet`. The full player's chevron closes the sheet with the same animation as the drag handle. `AndroidSheet` draws the note below the title when the caller supplies one. The queue opens without a title.

**In the code:** Android: `AndroidSheet` (`ui/components/AndroidSheet.kt`).
