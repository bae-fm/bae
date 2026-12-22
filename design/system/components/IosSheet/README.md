# IosSheet

A task with fields, up from the foot of a dimmed screen. A sheet with a `height` is partial height and floats 8 points in from the screen's sides and foot, with its grabber, bar and content drawn at 386/402 of their size, as iOS draws them; one with none is full height and reaches from under the status bar to the screen's foot and sides. The sheet shows its grabber, its bar of Cancel, the `title` and its `action` (`actionOff` dims the action until the fields are filled in), and its content. A sheet that only shows something has `done`: Done at the end and no Cancel.

`dimmed` dims the sheet while the long-press menu of a track row in it is open: `IosTrackRow` draws the pressed row and its menu over the dim. The screen under the sheet is `dimmed` too.

**In the code:** iOS: `IosSheet` (`apps/bae-ios/bae/Modules/IosComponents/IosSheet.swift`), the content of SwiftUI's `sheet`, which sets the sheet's corners and background; its `end` is the action, with `off`, Done, or Cancel alone.
