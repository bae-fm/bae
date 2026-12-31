# IosPictureViewer

A picture of a person opened from the pictures sheet on iOS, over black, filling the width, with where it is from under it (Kept in your library, or From Wikimedia Commons, not kept; `discogsNotice` shows Discogs' data notice under a picture from Discogs, in that line's place for a source's picture and under Kept in your library for the kept picture `discogsCopy` names) and its actions at the foot. A kept picture offers Remove and Use as main (off on the main picture); a source's picture offers Keep, and Kept, off, once the library holds a copy (`copied`). Close at the top start and each action are buttons, as in the app. A board that draws the viewer over a screen hides that screen from the reader (`aria-hidden`), as iOS does while a picture is open. `selected` is the picture opened, `Kept:2` or `Wikimedia Commons:1`.

**In the code:** iOS: `IosPictureViewer` (`apps/bae-ios/bae/Modules/IosComponents/IosPictureViewer.swift`).
