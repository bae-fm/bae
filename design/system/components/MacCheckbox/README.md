# MacCheckbox

A checkbox and its label, for an on/off choice that sits in a row of controls: "Group by artist". It is as wide as its box and label.

`alert` draws the suppression box of macOS's own alert, which macOS draws and MacAlert passes in: a 16-point box in macOS's grey with no edge until it is ticked. The app draws no such box, so the row has no shot.

**In the code:** macOS: BaeKit's `MacCheckbox` (`apps/BaeKit/Sources/BaeKitViews/MacCheckbox.swift`).
