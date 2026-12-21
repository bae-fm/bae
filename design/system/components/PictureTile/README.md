# PictureTile

One picture of a person, as the kept pictures, the pictures sheet and the viewer draw it: a square tile of the picture 72 points across, or round with `round`. `main` puts the Main chip on the picture the person's page shows, `chip` another chip (Kept, From this Mac), `platform` `ios` sets the chip in iOS's chip type, `selected` rings the tile in the accent, and `label` makes the tile a button that VoiceOver reads by that name, with its chip inside it, as the pictures sheet draws its tiles (a click picks the picture).

`AndroidPictureTile` uses Android's chip type. It adds an accent ring to the round main picture in the person editor.

**In the code:** macOS uses `PictureTile` in `MacKeptPictures`. Android uses `PictureTile` in `AndroidKeptPictures` and in the picture grids.
