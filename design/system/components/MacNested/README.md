# MacNested

What belongs to the row above it and is more than one setting: Discogs' key field with Save, and the notice that says the key was rejected or couldn't be checked, under "Search Discogs". It joins that row the way a `nested` `MacRow` does, with no line between them, so the box reads as one setting. A `MacFieldRow` inside keeps a row's padding; anything else sits on the rows' left edge.

A single setting under a switch is a `nested` `MacRow`, not this.

**In the code:** macOS: `MacNested` (`apps/bae-macos/bae/Modules/SettingsWindow/MacNested.swift`), in `MacSettingsImport`, `MacSettingsPlayback` and `MacSettingsSubsonic`.
