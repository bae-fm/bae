import AlbumTracks
import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import MacComponents
import MacServices
import PageHeading
import SwiftUI

/// The page of an album the library lacks, opened in the Library's place: its read while it
/// shows, which has bae read the album from its catalog, and the page once it arrives.
public struct MacLackedAlbum: View {
    @CountsBody(MacLackedAlbum.self)
    private var countsBody

    @Environment(AlbumDetailsReads.self)
    private var reads
    @Environment(UiStore.self)
    private var uiStore

    /// The id the lists give the album.
    let itemId: String

    @State
    private var page: BridgeLackedAlbum?
    @State
    private var error: DisplayError?
    @State
    private var reader: DetailReader<BridgeLackedAlbum>?

    public init(itemId: String) {
        self.itemId = itemId
    }

    public var body: some View {
        ScrollView {
            if let page {
                MacLackedAlbumPage(
                    page: page,
                    onOpen: { uiStore.navigate(to: $0) },
                    onOpenWork: { uiStore.openWorkPage($0) },
                    onViewInLibrary: page.heldAlbumId.map { albumId in
                        { uiStore.navigateToAlbum(albumId) }
                    }
                )
                .collapsesLibraryHeading()
            }
        }
        .overlay {
            if let error, page == nil {
                MacNotice(error: error, look: .centered)
            }
        }
        .readOnAppear { show() }
        .onDisappear { reader?.close() }
        .countsLayout(countsBody)
    }

    private func show() {
        let reader =
            reader
            ?? DetailReader(
                open: reads.lackedAlbum,
                onValue: { _, read in
                    page = read
                    error = nil
                },
                onError: { _, failure in
                    if page == nil {
                        error = DisplayError(failure)
                    }
                    else if let failure = DisplayError(failure) {
                        uiStore.showError(failure)
                    }
                }
            )
        self.reader = reader
        reader.show(itemId)
    }
}

/// The cover, the catalogs' links and the Discogs data notice at the left; the head over the
/// tracks and credits at the right.
private struct MacLackedAlbumPage: View {
    @CountsBody(MacLackedAlbumPage.self)
    private var countsBody

    @Environment(\.openURL)
    private var openURL

    let page: BridgeLackedAlbum
    let onOpen: (BridgePersonLink) -> Void
    let onOpenWork: (BridgeWorkPage) -> Void
    /// Opens the album in the library, once the library holds it.
    let onViewInLibrary: (() -> Void)?

    /// The left column's width, and the cover's side.
    private static let sideWidth: CGFloat = 300

    var body: some View {
        HStack(alignment: .top, spacing: ThemeSpace.page) {
            side
            VStack(alignment: .leading, spacing: ThemeSpace.section) {
                MacAlbumHeader(
                    notInLibraryTitle: page.title,
                    artists: artists,
                    year: page.year,
                    onOpenArtist: onOpen,
                    onViewInLibrary: onViewInLibrary
                )
                content
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }

    private var side: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.section) {
            Artwork(
                content: page.coverUrl.map(ImageContent.catalogCover),
                pointSize: Self.sideWidth,
                cornerRadius: ThemeRadius.cover,
                name: Text("Cover")
            )
            .frame(width: Self.sideWidth, height: Self.sideWidth)
            MacSiteLinks(
                links: page.catalogs.map { record in
                    MacSiteLink(
                        mark: SiteMarkKind(catalog: record.catalog),
                        name: bridgeCatalogName(catalog: record.catalog),
                        id: record.url.absoluteString,
                        open: { openURL(record.url) }
                    )
                }
            )
            if case .kept(let album) = page.content,
                let discogsPage = album.discogsPage
            {
                MacDiscogsDataNotice(page: discogsPage)
            }
        }
        .frame(width: Self.sideWidth, alignment: .leading)
        // The board lists the cover and the links before the head.
        .accessibilityElement(children: .contain)
        .accessibilitySortPriority(1)
    }

    /// The kept release's artists, else the line the lists print.
    private var artists: BridgeCreditLine {
        switch page.content {
        case .kept(let album):
            album.artistLine
        case .fetching(let credit), .unread(let credit, _, _):
            BridgeCreditLine(
                names: credit.map {
                    [BridgeCreditedName(name: $0, join: nil, link: nil)]
                } ?? []
            )
        }
    }

    /// What the page says of why it has no tracks or credits of the album.
    private func unreadLine(
        _ failure: BridgeLackedFailure,
        catalog: String
    ) -> Text {
        switch failure {
        case .unreachable:
            Text(
                "bae cannot reach \(catalog), so there are no tracks or credits yet.",
                tableName: "Person",
                bundle: .baeKit
            )
        case .needsKey:
            Text(verbatim: BridgeErrorCategory.discogsKeyMissing.localizedLine)
        case .keyRefused:
            Text(
                "Discogs refused the API key. Change it in import settings.",
                tableName: "Person",
                bundle: .baeKit
            )
        case .noRecord:
            Text(
                "\(catalog) has no record of this album, so there are no tracks or credits.",
                tableName: "Person",
                bundle: .baeKit
            )
        case .unreadable:
            Text(
                "bae could not read this album from \(catalog), so there are no tracks or credits.",
                tableName: "Person",
                bundle: .baeKit
            )
        }
    }

    @ViewBuilder
    private var content: some View {
        switch page.content {
        case .fetching:
            MacSpinner(
                Text(
                    "Fetching tracks and credits…",
                    tableName: "Person",
                    bundle: .baeKit
                )
            )
            .frame(maxWidth: .infinity)
            .padding(.vertical, ThemeSpace.page)
        case .unread(_, let catalog, let failure):
            MacNote(unreadLine(failure, catalog: catalog))
        case .kept(let album):
            MacLackedTracks(groups: album.trackGroups)
            MacDetailsCredits(
                sections: album.sections,
                pointerOver: nil,
                onOpen: onOpen,
                onOpenWork: onOpenWork
            )
        }
    }
}

/// The album's tracks as the album page lays its own out: a group for each
/// disc, in two columns where it has many, on rows that nothing plays.
private struct MacLackedTracks: View {
    @CountsBody(MacLackedTracks.self)
    private var countsBody

    let groups: [BridgeLackedTrackGroup]

    @ScaledMetric(relativeTo: .body)
    private var rowHeight: CGFloat = 40
    /// The height of a row with the track's artists under its title.
    @ScaledMetric(relativeTo: .body)
    private var rowHeightWithArtists: CGFloat = 52

    var body: some View {
        let positionWidth = MacTrackLead.widestNumber(
            of: groups.flatMap(\.tracks).map(\.position)
        )
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(groups.enumerated()), id: \.offset) { index, group in
                if let heading = group.heading {
                    MacEyebrow(verbatim: heading.text)
                        .padding(.top, index == 0 ? 0 : ThemeSpace.edge)
                        .padding(.bottom, ThemeSpace.compact)
                }
                TrackColumnSlots {
                    if let start = group.secondColumnStart {
                        column(
                            Array(group.tracks.prefix(Int(start))),
                            positionWidth: positionWidth
                        )
                        column(
                            Array(group.tracks.dropFirst(Int(start))),
                            positionWidth: positionWidth
                        )
                    }
                    else {
                        column(group.tracks, positionWidth: positionWidth)
                    }
                }
            }
        }
        .countsLayout(countsBody)
    }

    private func column(
        _ tracks: [BridgeLackedTrack],
        positionWidth: CGFloat
    ) -> some View {
        LazyVStack(alignment: .leading, spacing: 0) {
            ForEach(Array(tracks.enumerated()), id: \.offset) { _, track in
                let artists = track.artistLine?.text
                MacTrackRow(
                    lead: .number(text: track.position, width: positionWidth),
                    title: track.title,
                    subtitle: artists,
                    duration: track.duration.map(DurationClock.label) ?? "",
                    place: .album,
                    current: nil,
                    rating: .hidden
                )
                .frame(
                    height: artists == nil ? rowHeight : rowHeightWithArtists
                )
            }
        }
        // VoiceOver reads each column in track order before moving to the next.
        .accessibilityElement(children: .contain)
    }
}
