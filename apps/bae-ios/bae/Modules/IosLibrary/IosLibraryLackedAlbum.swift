import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The page of an album the library lacks, named by the id its catalogs'
/// lists give it: its cover, title, artists and year, then the tracks,
/// credits and catalog links of the release bae reads it from. While the page
/// shows, its read has bae read the album from its catalog.
public struct IosLibraryLackedAlbum: View {
    @CountsBody(IosLibraryLackedAlbum.self)
    private var countsBody

    let itemId: String
    let back: Text

    @Environment(AlbumDetailsReads.self)
    private var reads

    public init(itemId: String, back: Text) {
        self.itemId = itemId
        self.back = back
    }

    public var body: some View {
        DetailReadContainer(id: itemId, open: reads.lackedAlbum) { state, retry in
            IosLackedPageScreen(
                state: state,
                retry: retry,
                back: back,
                failureTitle: Text("Could not load this album"),
                unlisted: Text("MusicBrainz and Discogs no longer list this album."),
                subject: { page in
                    (page.title, .cover(page.coverUrl.map(ImageContent.catalogCover)))
                },
                content: { page, scroll in
                    LackedAlbumContent(page: page, scroll: scroll)
                }
            )
        }
        .countsLayout(countsBody)
    }
}

/// The page's head, then what bae has of the release, then its links and
/// Discogs' data notice, as the album page's details list them.
private struct LackedAlbumContent: View {
    @CountsBody(LackedAlbumContent.self)
    private var countsBody

    let page: BridgeLackedAlbum
    let scroll: IosPageScroll

    @Environment(\.openLibraryRoute)
    private var open

    var body: some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            IosAlbumHeader(
                notInLibraryTitle: page.title,
                artist: page.artistLine.text,
                year: page.year.map { PressingText.year($0) },
                cover: page.coverUrl.map(ImageContent.catalogCover),
                onViewInLibrary: page.heldAlbumId.map { albumId in
                    { open(.album(id: albumId)) }
                }
            )
            .iosPageHeader(scroll)
            content
            IosReleaseDetails(
                lines: [],
                sections: kept?.sections.map(\.page) ?? [],
                links: page.catalogs.map(\.link),
                discogsPage: kept?.discogsPage
            )
        }
        .countsLayout(countsBody)
    }

    private var kept: BridgeKeptLackedAlbum? {
        if case .kept(let album) = page.content {
            album
        }
        else {
            nil
        }
    }

    @ViewBuilder
    private var content: some View {
        switch page.content {
        case .fetching:
            IosSpinner(Text.fetchingTracksAndCredits)
                .frame(maxWidth: .infinity)
                .padding(.vertical, ThemeSpace.section)
                .padding(.horizontal, ThemeSpace.edge)
        case .unread(_, let catalog, let failure):
            IosNote(failure.albumLine(catalog: catalog))
        case .kept(let album):
            LackedTracks(groups: album.trackGroups)
        }
    }
}

/// The album's tracks as the album page lists its own, a group for each
/// disc, on rows that nothing plays.
private struct LackedTracks: View {
    @CountsBody(LackedTracks.self)
    private var countsBody

    let groups: [BridgeLackedTrackGroup]

    @Environment(\.dynamicTypeSize)
    private var dynamicTypeSize

    var body: some View {
        // The catalog prints the numbers, as "CD1-10", so the column fits
        // the longest.
        let column = IosTrackLead.positionColumn(
            of: groups.flatMap(\.tracks).map(\.position),
            dynamicTypeSize: dynamicTypeSize
        )
        ForEach(Array(groups.enumerated()), id: \.offset) { _, group in
            if let heading = group.heading {
                IosListHeading(Text(verbatim: heading.text))
            }
            ForEach(Array(group.tracks.enumerated()), id: \.offset) { _, track in
                IosTrackRow(
                    lead: .position(track.position, column: column),
                    cover: .none,
                    title: track.title,
                    line: track.artistLine?.text,
                    duration: track.duration.map(DurationClock.label) ?? "",
                    current: nil,
                    menu: nil,
                    tap: nil
                )
            }
        }
        .countsLayout(countsBody)
    }
}
