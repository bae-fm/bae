# AndroidPictureSections

The pictures of a person on Android, in a screen: a section for the kept pictures and one for each source it lists, each heading with its count, three pictures to a row. A phone lists Wikimedia Commons as its one source, the default of `sources`. The sources' pictures are fetched as it opens and never stored. A tap opens a picture (`AndroidPictureViewer`). With `discogsNotice`, the Discogs section ends with Discogs' data notice. `kept`, `main`, `copied`, `added` and `remote` (`fetching`, `busy`, `offline`) are as `MacPictureSections`'s.

**In the code:** Android: `AndroidPictureSections` (`ui/library/AndroidLibraryPersonPictures.kt`).
