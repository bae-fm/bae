# MacPersonPage

A person's page, for an artist, a composer or any credited person, in the browse split's card. A sidebar runs down the right from the top: the page's ⋯ menu (Edit…, Merge…, with no word for what the person is) and the person's links (`links`), drawn by `MacSiteLinks`: each a row with its site's mark and its name in the accent, no web address and no label over the rows. Beside it, the header holds the round picture and the name only, with the person's other names under the name when they have some (`aka`, Also known as); then the bio in secondary text, cut at four lines, with More under it only when it is cut (`bio`; a shorter bio draws no More) and its source under it (`source`, From Wikipedia); then the page's sections as children, under `MacListHeading`s that carry the section's count: Albums as tiles, Works as rows, Members or Member of for a band and its people as rows, then one section for each other role (Piano, Producer, Guitar).

Albums, Works and the role sections list what the library holds first, then what it lacks, by year, dimmed (`notInLibrary` of `MacArtistAlbumTile` and `MacLibraryRow`).

A long section shows two rows of tiles or five rows, and See all in its heading (`seeAll` of `MacListHeading`) opens the whole list. The round picture is a button that opens the person's pictures (`MacLightbox`). A person bae has no picture of draws an empty round picture (`noImage`), a button only when they link a record (`opensPictures`). `menuOpen` draws the ⋯ menu open. `scrolled` draws the page scrolled that many points, and `pinned` (`Works:2`) the section heading held at the top of the card while its rows scroll under it.

A click on a link opens the site at once for Wikipedia, Wikidata, Discogs and MusicBrainz; for any other site an alert asks first (Open link?).

When the bio or the picture is from Discogs, `discogsNotice` draws `MacDiscogsDataNotice` after the bio, and a bio from Discogs has no `source`. Members and Member of end with `MacDiscogsDataNotice` when Discogs named a membership they show.

**In the code:** macOS: `MacPersonPage` (`apps/bae-macos/bae/Modules/LibraryBrowse/MacPersonPage.swift`), in `MacBrowseSplit`.
