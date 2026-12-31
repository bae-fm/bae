# IosPersonPage

A person's page on iOS, for an artist, a composer or any credited person, inside `IosDetailScreen`: the centred header (the round picture and the name only, with the person's other names under the name when they have some, `aka`, Also known as), the bio in secondary text, cut at four lines, with More under it only when it is cut (`bio`; a shorter bio draws no More) and its source (`source`, From Wikipedia), then the page's sections as children, each a `IosListHeading` with its count over tiles-as-rows (`IosLibraryRow`): Albums, Works, Members or Member of for a band and its people, then one section for each other role. Links come last as rows, each with its site's mark and no web address (`links`); a click opens the site at once for Wikipedia, Wikidata, Discogs and MusicBrainz, and for any other site an alert asks first (Open link?).

A long section shows five rows and See all in its heading (`seeAll`). The round picture is a button that opens the person's pictures (`IosLightbox`). A person bae has no picture of draws an empty round picture (`noImage`), a button only when they link a record (`opensPictures`). `scrolled` draws the page scrolled that many points, with `pinned` (`Works:2`) the section heading held under the bar while its rows scroll; the bar shows the person's small picture and name at a strength in step with how much of the header is gone (`titlePicture` and `titleStrength` of `IosDetailScreen`).

When the bio or the picture is from Discogs, `discogsNotice` draws `IosDiscogsDataNotice` after the bio, and a bio from Discogs has no `source`. Members and Member of end with `IosDiscogsDataNotice` when Discogs named a membership they show.

The sections list what the library holds, then what it lacks. A row the library lacks is an `IosLibraryRow` with `notInLibrary`, and its heading says how many the library holds (`inLibrary`). A section of albums ends with `IosDiscogsDataNotice` when Discogs named an album the library lacks among the rows the section shows.

`listsNotice` draws one line above the sections where the lists of what the catalogs list for the person are not saved whole: `fetching` (*Fetching more albums and works…*, beside an `IosProgressRing` filled to `listsShare`, turning without one), `unreachable` or `noRecord`. It starts on the headings' edge.

**In the code:** iOS: `IosPersonPage` (`apps/bae-ios/bae/Modules/IosComponents/IosPersonPage.swift`), which `IosLibraryPerson` fills.
