# MacReleaseDetails

The Details sheet's content, drawn in a `MacModal` 1100pt wide: the album's title with its artist under it and Done (`MacModalHeader`), then two columns. At the left are three sections, each left out when it has nothing in it:

- **Release:** label, catalog number, country, released, medium, length and audio, each as a label and its value (`release`, "label|value" entries separated by semicolons).
- **Catalogs:** one link for each catalog that describes the release, such as Open on MusicBrainz (`catalogs`, comma-separated, listed in the order the caller gives).
- **Files:** each file no track plays from, with its kind and size (`files`, "name|kind|size" entries). A file opens in the document viewer.

At the right are the credits, in the spec's order (`musicians`, `works`, `production`, `other`): "name|role|tracks" entries, where the tracks say which tracks the credit covers and are left out when it covers every track ("Tracks 1, 3, and 7", "Tracks 1 to 6", "Track 10"). A work is "title|composers|tracks", its composers joined by " and ", and an entry that starts with "+" is a part, indented under the work above it. The column is left out when the release has no credits.

A work opens its work page, a file the document viewer and a catalog link its catalog page. A name opens the artist's page or composer page when bae has one for them, and is plain text otherwise (`plain`, names). Links draw in the row's own text colour and underline under the pointer (`hover` draws the named link as it is under the pointer).

**In the code:** macOS: none yet.
