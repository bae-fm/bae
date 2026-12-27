# AndroidPersonPage

A person's page on Android, for an artist, a composer or any credited person, inside `AndroidDetailScreen`: the centred header (the round picture and the name only, with the person's other names under the name when they have some, `aka`, Also known as), the bio in secondary text, cut at four lines, with More under it only when it is cut (`bio`; a shorter bio draws no More) and its source (`source`, From Wikipedia), then the page's sections as children, each a `AndroidSearchSection` with its count over tiles-as-rows (`AndroidLibraryRow`): Albums, Works, Members or Member of for a band and its people, then one section for each other role. Links come last as rows, each with its site's mark and no web address (`links`); a click opens the site at once for Wikipedia, Wikidata, Discogs and MusicBrainz, and for any other site an alert asks first (Open link?).

A long section shows five rows and See all in its heading (`seeAll`). A person bae has no picture of draws an empty round picture (`noImage`). `scrolled` draws the page scrolled that many points, with `pinned` (`Works:2`) the section heading held under the bar while its rows scroll; the bar shows the person's small picture and name at a strength in step with how much of the header is gone (`titlePicture` and `titleStrength` of `AndroidDetailScreen`).

When the bio or the picture is from Discogs, `discogsNotice` draws `AndroidDiscogsDataNotice` after the bio, and a bio from Discogs has no `source`. Members and Member of end with `AndroidDiscogsDataNotice` when Discogs named a membership they show.

**In the code:** Android: `AndroidPersonPage` (`ui/library/AndroidPersonPage.kt`).
