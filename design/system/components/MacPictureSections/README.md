# MacPictureSections

The pictures sheet of a person, the content of a large `MacSheet` 1100 points wide: Pictures with Add picture… and Done, then one section for the kept pictures and one for each linked source, each heading with its count. The sources' pictures are fetched when the sheet opens and never stored. With `discogsNotice`, the Discogs section ends with Discogs' data notice. Beside the list, `MacPictureViewer` shows the picked picture (`selected`). `remote`: `fetching` shows a spinner where the sources' sections go; `busy` says beside it that MusicBrainz is busy; `offline` says bae can't reach the sources and shows the kept pictures alone. `added`: the picture picked with Add picture… joined the kept pictures.

**In the code:** macOS: `MacPictureSections` (`apps/bae-macos/bae/Modules/LibraryKit/PictureGallery/MacPictureSections.swift`), which `MacLibraryPersonEdit` shows over itself at the editor's size.
