# MacPictureViewer

The picture picked in the pictures sheet (`MacPictureSections`), large on a well beside the sections, with whose it is and where it is from (Kept in your library, or From Wikimedia Commons, not kept; `discogsNotice` shows Discogs' data notice under a picture from Discogs, in that line's place for a source's picture and under Kept in your library for the kept picture `discogsCopy` names) and its actions: a kept picture offers Remove and Use as main (off on the main picture); a source's picture offers Keep, which copies it into the library, and shows Kept, off, once the library holds a copy (`copied`). `selected` is the picked picture, `Kept:2` or `Discogs:1`, and `title` the person's name.

**In the code:** macOS: `MacPictureViewer` (`apps/bae-macos/bae/Modules/LibraryKit/PictureGallery/MacPictureViewer.swift`).
