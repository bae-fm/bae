# MacSpinner

macOS's own spinner: eight spokes fading round the wheel. For a wait with no length and no words of its own, such as a list still filling. With `label`, the words say what is happening, ending in an ellipsis: "Looking for receivers…". A wait whose length is known, or a step of a flow, is a `MacProgress`.

Alone, VoiceOver reads it as Loading, or as its words. Inside a button that names itself, such as the import list's Scanning folders, the button's name is all VoiceOver reads.

**In the code:** macOS: BaeKit's `MacSpinner` (`apps/BaeKit/Sources/BaeKitViews/MacSpinner.swift`).
