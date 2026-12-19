# MacContentUnavailable

SwiftUI's empty-pane message: a title, an optional line under it, and the children as its actions in a row under the text, centered in what's left of the pane. As in SwiftUI's `ContentUnavailableView`, the actions sit 12pt further under the text than the line sits under the title, 17pt apart, with 11pt of empty room before them, so the buttons sit 5.5pt right of the text's centre. With no actions, the text sits above the pane's middle, as in the app: 3pt for a title alone, 9pt with a line under it. No glyph sits above the title, not even for a pane that failed to load: the title says what happened.

**In the code:** macOS: `MacContentUnavailable` (`apps/bae-macos/bae/Modules/MacComponents/MacContentUnavailable.swift`).
