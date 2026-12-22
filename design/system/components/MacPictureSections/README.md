# MacPictureSections

The pictures sheet of a person, the content of a large `MacSheet` 1100 points wide: Pictures with Add picture… and Done, then one section for the kept pictures and one for each linked source, each heading with its count. The sources' pictures are fetched when the sheet opens and never stored. Beside the list, the picked picture large, where it is from, and its actions: a kept picture offers Remove and Use as main (off on the main picture); a source's picture offers Keep, which copies it into the library, and shows Kept, off, once the library holds a copy (`copied`). `remote`: `fetching` shows a spinner where the sources' sections go; `offline` says bae can't reach the sources and shows the kept pictures alone. `added`: the picture picked with Add picture… joined the kept pictures.

**In the code:** macOS: `MacPictureSections` (`Views/Library/Browse/MacPictureSections.swift`), which `MacLibraryPersonEdit` shows over itself at the editor's size.
