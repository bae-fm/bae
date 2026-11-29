import BaeKit
import SwiftUI

/// The Composers view: the library's composers under its sort, each row
/// opening the composer's page.
struct ComposerListContainer: View {
    let criteria: [BridgeComposerSortCriterion]

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages

    var body: some View {
        PaginatedListContainer(key: criteria) {
            PaginatedList(
                queries: library.composerList(criteria),
                onError: { [messages] in messages.show($0) }
            )
        } content: { list in
            LibraryListState(
                list,
                failed: Text("Could not read your library"),
                empty: Text("No composers")
            ) {
                ComposerRows(list: list)
            }
        }
    }
}

private struct ComposerRows: View {
    let list: PaginatedList<BridgeComposerSummary>

    @Environment(\.openLibraryRoute)
    private var open
    @State
    private var rowHeight: CGFloat?

    var body: some View {
        LazyVStack(spacing: 0) {
            ForEach(0..<list.positionCount, id: \.self) { position in
                row(list.row(at: position), first: position == 0)
                    .measuresRow(into: $rowHeight)
                    .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                        await list.holdPage(containing: position)
                    }
            }
        }
        .fitsWindow(of: list, rowHeight: rowHeight)
    }

    @ViewBuilder
    private func row(_ composer: BridgeComposerSummary?, first: Bool) -> some View {
        if let composer {
            IosLibraryRow(
                title: composer.name,
                subtitle: composer.countLine.localizedLine,
                art: .picture(composer.image.map(ImageContent.libraryImage)),
                first: first
            ) {
                open(.composer(id: composer.artistId))
            }
        }
        else {
            Color.clear.frame(height: ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
        }
    }
}
