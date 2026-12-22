# MacCoverTile

One picture in the cover gallery: the picture in its own shape at a fixed height of 112px (`ratio`, its width over its height; a 2:1 booklet spread is 224px wide), with no frame, over its name (`name`, in the row-title type) and an optional second line (`detail`, in the detail type and the secondary colour). The name says only what the picture shows, since the section's heading names the source. `cover` puts the Cover chip (a neutral `StatusChip`) after the name, on the saved cover's tile. `image` stands for the picture (the board draws artwork seeded by it, the name unless given). `selected` rings the picture the preview shows, and VoiceOver reads that tile as selected. The tile is one button.

**In the code:** macOS: `MacCoverTile` (`apps/bae-macos/bae/Modules/ReleaseEditing/ImportConfirmation/MacCoverTile.swift`).
