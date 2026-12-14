# MergePreview

What a merge shows before it merges: the two people side by side, each with its picture (an empty one for a person bae has no picture of) and the sections its page has instead of a count, an arrow, then the one page they become, outlined in the accent, with every section of both. The sections are `Name:count`; the count is how many the section lists. `inset` sets the preview in from a sheet's edges, as on iOS. `platform` (android) sets the cards in Android's detail type; without it they are in the Mac's.

**In the code:** macOS: `MergePreview` (`Views/Library/Browse/MergePreview.swift`), in the merge sheet. Android: `MergePreview` (`bae-android/app/src/main/java/fm/bae/app/ui/library/MergePreview.kt`), in the merge dialog. iOS: `MergePreview` (`bae-ios/bae/bae/Components/MergePreview.swift`), in the merge sheet's second step. It draws the two people and the merged page's sections, which is all core hands over: the board's per-person sections and counts have no read.
