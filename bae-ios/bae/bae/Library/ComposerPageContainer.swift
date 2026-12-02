import BaeKit
import SwiftUI

/// A composer's page: the composer's row, then their works, with each
/// work's parts set in under it, the releases that credit them and the
/// recordings that do, under a heading for each part; each row opens its
/// page, and a track is the track row with the track menu.
struct ComposerPageContainer: View {
    let composerId: String
    let back: Text

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        IosDetailScreen(back: back) {
            EmptyView()
        } content: {
            DetailReadContainer(id: composerId, open: library.composerDetail) { state, retry in
                switch state {
                case .reading, .missing:
                    EmptyView()
                case .failed(let error):
                    DetailReadFailure(
                        title: Text("Could not load this composer"),
                        error: error,
                        retry: retry
                    )
                case .read(let detail):
                    TrackMenuHost { opener in
                        LazyVStack(alignment: .leading, spacing: 0) {
                            IosLibraryRow(
                                title: detail.composer.name,
                                subtitle: detail.composer.countLine.localizedLine,
                                art: .picture(detail.composer.image.map(ImageContent.libraryImage)),
                                first: true,
                                action: nil
                            )
                            PaginatedListContainer(key: composerId) {
                                ComposerDetailRowList(
                                    queries: library.composerPageList(composerId),
                                    onError: { [messages] in messages.show($0) }
                                )
                            } content: { rows in
                                ComposerPageRows(rows: rows, opener: opener)
                            }
                        }
                    }
                }
            }
        } nowPlaying: {
            IosNowPlayingBarContainer()
        }
    }
}

/// The composer page's rows in core's order, a heading over each part.
private struct ComposerPageRows: View {
    let rows: ComposerDetailRowList
    let opener: TrackMenuOpener

    @Environment(\.openLibraryRoute)
    private var open
    @State
    private var rowHeight: CGFloat?

    var body: some View {
        // The stack lays the rows out one under another. A modifier on the
        // bare ForEach wraps all its rows in one view, which draws them on
        // top of each other and lets VoiceOver order them by one frame.
        LazyVStack(alignment: .leading, spacing: 0) {
            ForEach(0..<rows.positionCount, id: \.self) { position in
                row(rows.row(at: position))
                    .measuresRow(into: $rowHeight)
                    .task(id: RowLoadID(epoch: rows.loadEpoch, index: position)) {
                        await rows.holdPage(containing: position)
                    }
            }
        }
        .fitsWindow(of: rows, rowHeight: rowHeight)
    }

    @ViewBuilder
    private func row(_ row: BridgeComposerDetailRow?) -> some View {
        if let row {
            VStack(alignment: .leading, spacing: 0) {
                if let heading = row.heading {
                    IosListHeading(title(heading))
                }
                item(row.item, first: row.heading != nil)
            }
        }
        else {
            Color.clear.frame(height: ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
        }
    }

    @ViewBuilder
    private func item(_ item: BridgeComposerDetailItem, first: Bool) -> some View {
        switch item {
        case .work(let work, let part):
            IosLibraryRow(
                title: work.title,
                subtitle: work.composerNames,
                art: .cover(work.representativeCover.map(ImageContent.libraryImage)),
                part: part,
                first: first
            ) {
                open(.work(id: work.workId))
            }
        case .releaseCredit(let credit):
            IosLibraryRow(
                title: credit.albumTitle,
                subtitle: credit.role.text,
                art: .none,
                first: first
            ) {
                open(.album(id: credit.albumId))
            }
        case .trackCredit(let credit):
            TrackRow(listed: credit.track, opener: opener, first: first, tap: .opensAlbum)
        }
    }

    private func title(_ heading: BridgeComposerHeading) -> Text {
        switch heading {
        case .works: Text("Works")
        case .credits: Text("Credits")
        case .recordings: Text("Recordings")
        }
    }
}
