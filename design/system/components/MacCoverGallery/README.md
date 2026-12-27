# MacCoverGallery

The cover gallery shows Change cover and Done over a list of sections, one for each source: Your files; Embedded, only when the release has embedded pictures (`embedded`, each `Type/files`); then one for each catalog that offered pictures (`catalogs`, `Catalog:Front,Back;Other:Front`). Each heading is the heading type with the section's count after it in secondary text. While the list scrolls, the heading of the section at the top stays at the top, on the sheet's background, and a hairline rule under it shows it is stuck (`scrolled` draws the list scrolled so that the named section's heading is stuck). The gallery has no Refresh, since opening the sheet fetches, and no Source pop-up, since the sections split the pictures by source.

A tile names only what its picture shows. The saved cover's own tile carries the Cover chip (`cover`, as `Section:name`, the first release file unless given). `cover: 'orphan'` draws a saved cover that no listed picture matches as a tile of its own, first, in a section named Cover. The preview shows the selected tile (`selected`, the saved cover unless given) with its section as its source (Library for the Cover section), and Use as cover under it.

The Discogs section ends with Discogs' data notice after its last picture, and the preview of a Discogs picture shows the notice in the place of its source.

`remote` replaces the catalog sections: `unlinked` shows No linked release, `fetching` shows a spinner, and `failed` shows a notice with Retry at its right, which says why when `failure` gives the app's words, with Details behind them.

Each tile is a `MacCoverTile`, and the preview is a `MacCoverPreview`.

**In the code:** macOS: `MacCoverGallery` (`apps/bae-macos/bae/Modules/ReleaseEditing/ImportConfirmation/MacCoverGallery.swift`) in `MacAlbumChangeCover`.
