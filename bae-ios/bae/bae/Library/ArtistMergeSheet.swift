import BaeKit
import SwiftUI

/// The sheet that finds the artist to merge `artist` with: a field of what
/// to find, which has the focus as the sheet opens, and the artists it
/// finds, every one but `artist`, each with its album count. Picking one
/// hands it to `onPick`; Cancel closes the sheet. The field opens with
/// `text`, which is empty as the page opens the sheet.
struct ArtistMergeSheet: View {
    let artistId: String
    let name: String
    let onPick: (BridgeArtistSummary) -> Void

    @State
    private var text: String

    @Environment(Library.self)
    private var library
    @Environment(SessionMessages.self)
    private var messages
    @FocusState
    private var isFieldFocused: Bool

    init(
        artistId: String,
        name: String,
        text: String = "",
        onPick: @escaping (BridgeArtistSummary) -> Void
    ) {
        self.artistId = artistId
        self.name = name
        self._text = State(initialValue: text)
        self.onPick = onPick
    }

    var body: some View {
        IosSheet(Text("Merge \(name) with"), end: .cancel) {
            ScrollView {
                IosSection {
                    IosList {
                        IosTextField(
                            text: $text,
                            placeholder: Text(verbatim: ""),
                            title: Text("Artist")
                        )
                        .focused($isFieldFocused)
                    }
                }
                PaginatedListContainer(key: text) {
                    PaginatedList(
                        queries: library.artistMergeSearch(artistId, text),
                        onError: { [messages] in messages.show($0) }
                    )
                } content: { list in
                    ArtistMergeRows(list: list, onPick: onPick)
                }
            }
        }
        .onAppear { isFieldFocused = true }
    }
}

/// The artists a merge's field finds, as the artist list draws them, in a
/// list of their own once there are any.
private struct ArtistMergeRows: View {
    let list: PaginatedList<BridgeArtistSummary>
    let onPick: (BridgeArtistSummary) -> Void

    var body: some View {
        if let count = list.count, count.rows > 0 {
            IosSection {
                IosList {
                    ForEach(0..<list.positionCount, id: \.self) { position in
                        row(list.row(at: position), first: position == 0)
                            .task(id: RowLoadID(epoch: list.loadEpoch, index: position)) {
                                await list.holdPage(containing: position)
                            }
                    }
                }
            }
        }
    }

    @ViewBuilder
    private func row(_ other: BridgeArtistSummary?, first: Bool) -> some View {
        if let other {
            IosLibraryRow(
                title: other.name,
                subtitle: other.countLine.localizedLine,
                art: .picture(other.image.map(ImageContent.libraryImage)),
                first: first
            ) {
                onPick(other)
            }
        }
        else {
            Color.clear.frame(height: ThemeSize.rowArtwork + 2 * ThemeSpace.compact)
        }
    }
}
