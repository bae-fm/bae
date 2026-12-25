# MacAlert

macOS's own alert, NSAlert presented as a sheet on its window, as macOS 27 draws it: centred over the window, which macOS dims as it dims the window behind any sheet, with the app icon at the top, the bold title and the message in the body type, and the system's buttons. bae draws no alert of its own. A board places the alert inside its window. The message keeps its line breaks, so an error alert puts its fault a blank line under its first line.

A message taller than fifteen and a half lines scrolls in NSAlert's accessory view, and the title, the causes, the checkbox and the buttons stay in place. The half line shows that the text goes on. NSAlert scrolls no message itself, so the app draws this one, in `on-glass`. An alert with such a message takes NSAlert's wide layout: 520 points wide, the icon at the top left, the words and the causes in a column beside it, and the buttons at the bottom right, each as wide as its label needs.

A title and message that each fit on one line centre the icon and words, as macOS centres a short alert; a title or message that wraps, `details` or `suppress` sets them on the left.

Two buttons sit side by side at equal width with the default on the right; three or more stack, and so do two when a label is wider than its half of the row, the default on top. List the default first and Cancel last; each button is `size="alert"`. The default is `kind="primary"`, in the accent, or `destructive` when it removes something, in macOS's red over a wash of it: Return does not press a destructive default. Escape presses Cancel.

`details` (an error's causes, one a line) adds a `MacErrorDetails` under the message, in NSAlert's accessory view: the Activity panel's problems open such an alert. `suppress` adds NSAlert's checkbox that stops the alert asking again, under the message ("Do not show this again"; `suppressOn` ticks it); a setting where the choice belongs turns the alert back on.

macOS draws the alert's face, its words, its corners, its buttons' grey and red and its checkbox, and the app cannot colour them. The face is macOS's glass: the `glass` token over a blur of what is behind it (`size-glass-blur`), so a cover behind the alert tints it. The words and buttons use the colours macOS draws on its glass (`on-glass`, `glass-control`, `glass-danger`, `glass-danger-wash`), which the Mac shots measure of an alert on macOS 27, and the default button uses bae's accent (`accent-selection`), which macOS gives bae's alert on a Mac set to the multicolour accent. A message with a blank line in it starts further under the title, where AppKit puts it.

`overSheet`: the alert is raised over a sheet and hangs from it. macOS then dims only that sheet: the window keeps the dimming of the sheet under, so a board gives that sheet `dimmed`, as it does under a nested sheet. `undimmed`: macOS greys nothing behind an alert on the Storage Manager window, so a board over that window sets it. VoiceOver reads the alert and its icon as "alert", then the words, then the buttons in the order they show.

**In the code:** macOS: BaeKit's `.macAlert(item:)`, `.macAlert(isPresented:)` and `AlertAsker` (`apps/BaeKit/Sources/BaeKitViews/SystemAlert.swift`), which present an `NSAlert` with `beginSheetModal(for:)`; `details` is the `MacAlertWords` details, and `suppress` its suppression.
