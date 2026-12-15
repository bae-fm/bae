import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The Artists view: the library's artists under its sort, each row opening
/// the artist's page.
struct ArtistListContainer: View {
    @CountsBody(ArtistListContainer.self)
    private var countsBody

    let criteria: [BridgeArtistSortCriterion]

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        PaginatedListContainer(key: criteria) {
            PaginatedList(
                queries: library.artistList(criteria),
                onError: { [messages] in messages.show($0) }
            )
        } content: { list in
            LibraryListState(
                list,
                failed: Text("Could not read your library"),
                empty: Text("No artists")
            ) {
                ArtistRows(list: list)
            }
        }
        .countsLayout(countsBody)
    }
}

private struct ArtistRows: View {
    @CountsBody(ArtistRows.self)
    private var countsBody

    let list: PaginatedList<BridgeArtistSummary>

    @Environment(\.openLibraryRoute)
    private var open
    @State
    private var rowHeight: CGFloat?

    var body: some View {
        LazyVStack(spacing: 0) {
            ForEach(0..<list.positionCount, id: \.self) { position in
                row(list.row(at: position))
                    .measuresRow(into: $rowHeight)
                    .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                        await list.holdPage(containing: position)
                    }
            }
        }
        .fitsWindow(of: list, rowHeight: rowHeight)
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func row(_ artist: BridgeArtistSummary?) -> some View {
        if let artist {
            IosLibraryRow(
                title: artist.name,
                subtitle: artist.countLine.localizedLine,
                art: .picture(artist.image.map(ImageContent.libraryImage))
            ) {
                open(.artist(id: artist.personId))
            }
        }
        else {
            Color.clear.frame(height: ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
        }
    }
}
