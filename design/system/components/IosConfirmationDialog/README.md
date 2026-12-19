# IosConfirmationDialog

A destructive choice, as iOS asks it: a popover pointing at the control that asked, its `title` and `message` over a pill for each button, and no Cancel, since a tap outside closes it. The screen under it stays undimmed. Each button is `{ label, destructive }`; `destructive` draws it in red. `arrow` (`down`, `up` or `right`), `x` and `y` place the popover's tip on the screen. A choice that loses nothing is an `IosAlert`.

**In the code:** iOS: SwiftUI's `confirmationDialog`; nothing to build.
