# IosConfirmationDialog

A destructive choice, as iOS asks it: a popover pointing at the control that asked, its `title` and `message` over a pill for each button, and no Cancel, since a tap outside closes it. The screen under it stays undimmed. Each button is `{ label, destructive }`; `destructive` draws it in red. `arrow` says which way the tip points: `down` at a control under the popover, or `right` at a control at the screen's end. `x` and `y` place the tip on the screen. A popover beside its control centres on the tip, unless `top` gives the top iOS moves it down to, under the status bar. A choice that loses nothing is an `IosAlert`.

**In the code:** iOS: SwiftUI's `confirmationDialog` on the control the person tapped, so iOS points the popover at it; a component that draws that control takes an `IosConfirmation`.
