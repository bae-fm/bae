# MacCoverPreview

The cover gallery's preview of the picked picture, 400px wide on the well: the picture as large as a 300px-tall stage holds, in its own shape (`image`, `ratio`), a button named View in lightbox that opens it there, its name (`name`) in the heading type, where it comes from (`source`) in the secondary colour (for a `source` of Discogs, Discogs' data notice in that place), its place among the gallery's pictures (`position` of `count`) between the Previous image and Next image buttons (both off when the gallery has one picture), then Use as cover (primary), off while the preview shows the saved cover (`saved`). With no picture (`empty`), it says No cover art available over Use as cover, off.

**In the code:** macOS: `MacCoverPreview` (`apps/bae-macos/bae/Modules/ReleaseEditing/ImportConfirmation/MacCoverPreview.swift`), in `MacCoverGallery`.
