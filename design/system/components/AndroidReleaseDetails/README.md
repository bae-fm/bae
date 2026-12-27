# AndroidReleaseDetails

The release's details on the album page, under its last track; a phone has no Details screen. First the release lines in the detail style: the label and catalog number with the country, the medium and length, and the audio. Then the credits, one section under another in this order: Musicians, Works, Production, Other, each under a `AndroidSearchSection`. Then the release's links, as the person page's link rows: each site's mark and its name in the accent. Last, when the release shows data from Discogs (`discogsNotice`), `AndroidDiscogsDataNotice`. A section with nothing in it is left out.

The musicians are `AndroidLibraryRow`s: the person's round picture, their name as a link in the accent over the instrument, and the tracks the credit covers at the row's end, left out when it covers every track. A work reads its title in the accent over one text, "by" and its writers, each writer a link in the accent inside it, with its tracks at the row's end, and a work's parts start where the album page's track titles start. A Production or Other row reads the role in grey over the name in the accent, with its tracks at the row's end.

The block spans the screen, and every row is 16 dp in from the screen's edges, so the release lines, the headings and the pictures start where the track numbers start, and a credit's tracks end where the track lengths end.

Props are as `MacReleaseDetails` takes them: `release`, `catalogs`, `musicians`, `works`, `production` and `other`. A work opens its work page and a link its site; a name opens the artist's page or composer page when bae has one for them.

**In the code:** Android: `AndroidReleaseDetails` (`apps/bae-android/app/src/main/java/fm/bae/app/ui/albumpage/AndroidReleaseDetails.kt`).
