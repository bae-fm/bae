import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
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
            MacPlaylistsNewPlaylist(
                // While the sheet closes, it shows the error it had before
                // `newPlaylistSheet` became nil.
                error: (uiStore.newPlaylistSheet ?? sheet).error,
                onCancel: {
                    creating.cancel()
                    uiStore.newPlaylistSheet = nil
                },
                onCreate: { create(sheet.picked, name: $0, sharing: $1) }
            )
        }
    }

    /// Make the playlist named `name`, which `sharing` says who sees, holding
    /// the `picked` tracks, and open its page in the side pane; a failure
    /// stays in the sheet, which stays open.
    private func create(
        _ picked: DraggedTracks,
        name: String,
        sharing: BridgeSharing
    ) {
        let library = library
        let uiStore = uiStore
        let counted: CancellableTaskSlot.TaskStart = {
            UnansweredCommand.task(counting: library.unanswered, $0)
        }
        creating.replace(starting: counted) {
            do {
                let playlistId = try await library.playlistWrites
                    .createOfPicked(
                        picked.list,
                        name,
                        sharing,
                        picked.trackIds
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
