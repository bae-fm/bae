import BaeKit
import BaeKitConcurrency
import BaeKitServices
import MacServices
import SwiftUI

extension View {
    /// Show the New playlist sheet over this view while `UiStore` holds its
    /// state, and open the playlist it makes in the side pane.
    public func newPlaylistSheet() -> some View {
        modifier(NewPlaylistSheetPresenter())
    }
}

/// The New playlist sheet over the window, from wherever the person asked
/// for it: the side pane's +, or a track's Add to playlist menu.
private struct NewPlaylistSheetPresenter: ViewModifier {
    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore

    /// The creation Create started, which Cancel stops.
    @State
    private var creating = CancellableTaskSlot()

    func body(content: Content) -> some View {
        content.sheet(
            item: Binding(
                get: { uiStore.newPlaylistSheet },
                set: { uiStore.newPlaylistSheet = $0 }
            )
        ) { sheet in
            NewPlaylistSheet(
                // While the sheet closes, it shows the state it had before
                // `newPlaylistSheet` became nil, and writes nothing back: its
                // name field ends editing after Cancel.
                state: Binding(
                    get: { uiStore.newPlaylistSheet ?? sheet },
                    set: { changed in
                        guard uiStore.newPlaylistSheet != nil else { return }
                        uiStore.newPlaylistSheet = changed
                    }
                ),
                onCancel: {
                    creating.cancel()
                    uiStore.newPlaylistSheet = nil
                },
                onCreate: create
            )
        }
    }

    /// Make the playlist `sheet` describes and open its page in the side
    /// pane; a failure stays in the sheet, which stays open.
    private func create(_ sheet: NewPlaylistSheetState) {
        let library = library
        let uiStore = uiStore
        creating.replace {
            do {
                let playlistId = try await library.playlistWrites
                    .createOfPicked(
                        sheet.picked.list,
                        sheet.name,
                        sheet.sharing,
                        sheet.picked.trackIds
                    )
                // Cancel, while the write ran, leaves the screen as it was.
                guard !Task.isCancelled else { return }
                uiStore.openPlaylist(playlistId)
                uiStore.newPlaylistSheet = nil
            }
            catch {
                uiStore.newPlaylistSheet?.error = DisplayError(error)
            }
        }
    }
}
