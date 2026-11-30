# IosSheet

A task with fields, floating 8 points in from the screen's sides over a dimmed screen: its grabber, its bar of Cancel, the `title` and its `action` (`actionOff` dims the action until the fields are filled in), and its content. A sheet that only shows something has `done`: Done at the end and no Cancel.

**In the code:** iOS: `IosSheet` (`bae-ios/bae/bae/Components/IosSheet.swift`), the content of SwiftUI's `sheet`, which sets the sheet's corners and background; its `end` is the action, with `off`, Done, or Cancel alone.
