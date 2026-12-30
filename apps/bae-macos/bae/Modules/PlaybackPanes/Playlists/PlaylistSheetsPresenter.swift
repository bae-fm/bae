import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import MacServices
import SwiftUI
import os.log

private let logger = Logger.bae("PlaylistSheets")

extension View {
    /// Show the New playlist and Edit playlist sheets over this view while
    /// `UiStore` holds their state.
    public func playlistSheets() -> some View {
        modifier(PlaylistSheetsPresenter())
    }
}

/// The playlists' sheets over the window. New playlist comes from wherever the
/// person asked for it, the side pane's + or a track's Add to playlist menu,
/// and opens the playlist it makes in the side pane. Edit playlist comes from
/// a playlist's page, which goes when its playlist does, so the window
/// presents its sheet: SwiftUI closes a sheet inside the window's layout pass
/// when the view that presents it goes.
private struct PlaylistSheetsPresenter: ViewModifier {
    @Environment(Library.self)
    private var library
    @Environment(UiStore.self)
    private var uiStore
    @Environment(\.commandCount)
    private var commandCount

    /// The creation Create started, which Cancel and Escape stop.
    @State
    private var creating = CancellableTaskSlot()
    /// How many times Create was pressed in each New playlist sheet, so that
    /// a creation knows that a newer one from its sheet replaced it.
    @State
    private var presses: [NewPlaylistSheetState.ID: Int] = [:]

    func body(content: Content) -> some View {
        content
            .sheet(
                item: Binding(
                    get: { uiStore.newPlaylistSheet },
                    // SwiftUI sets the item only to close the sheet itself, as
                    // on Escape from the name field, which presses no button.
                    set: { _ in cancelNewPlaylist() }
                )
            ) { sheet in
                MacPlaylistsNewPlaylist(
                    // While the sheet closes, it shows the error it had before
                    // `newPlaylistSheet` became nil.
                    error: (uiStore.newPlaylistSheet ?? sheet).error,
                    onCancel: { cancelNewPlaylist() },
                    onCreate: { create(sheet, name: $0, sharing: $1) }
                )
            }
            .sheet(
                item: Binding(
                    get: { uiStore.editPlaylistSheet },
                    set: { uiStore.editPlaylistSheet = $0 }
                )
            ) { sheet in
                MacPlaylistsEdit(
                    // While the sheet closes, it shows the error it had before
                    // `editPlaylistSheet` became nil.
                    state: uiStore.editPlaylistSheet ?? sheet,
                    onCancel: { uiStore.editPlaylistSheet = nil },
                    onSave: { save(sheet, name: $0, sharing: $1) }
                )
            }
    }

    /// Close the New playlist sheet, and stop the creation it started.
    private func cancelNewPlaylist() {
        creating.cancel()
        uiStore.newPlaylistSheet = nil
    }

    /// Make the playlist named `name`, which `sharing` says who sees, holding
    /// the tracks `sheet` picked, and open its page in the side pane; a
    /// failure stays in the sheet, which stays open, and shows in an alert
    /// once the sheet is gone.
    private func create(
        _ sheet: NewPlaylistSheetState,
        name: String,
        sharing: BridgeSharing
    ) {
        let library = library
        let uiStore = uiStore
        let picked = sheet.picked
        presses[sheet.id, default: 0] += 1
        let press = presses[sheet.id]
        creating.replace(counting: library.unanswered) {
            do {
                let playlistId = try await library.playlistWrites
                    .createOfPicked(
                        picked.list,
                        name,
                        sharing,
                        picked.trackIds
                    )
                // A sheet cancelled while the write ran leaves the screen as
                // it was.
                guard !Task.isCancelled else { return }
                uiStore.openPlaylist(playlistId)
                uiStore.newPlaylistSheet = nil
            }
            catch {
                // A newer Create from this sheet says how the creation ends.
                guard presses[sheet.id] == press else {
                    logger.failure("A replaced playlist creation failed", error)
                    return
                }
                uiStore.showNewPlaylistFailure(error, of: sheet.id)
            }
        }
    }

    /// Save `name` and `sharing`, who sees it, as the playlist of `sheet` in
    /// one write. Closing the sheet does not stop the write.
    private func save(
        _ sheet: EditPlaylistSheetState,
        name: String,
        sharing: BridgeSharing
    ) {
        let library = library
        let uiStore = uiStore
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await library.playlistWrites.edit(
                    sheet.playlistId,
                    name,
                    sharing
                )
                uiStore.closeEditPlaylist(sheet.id)
            }
            catch {
                uiStore.showEditPlaylistFailure(error, of: sheet.id)
            }
        }
    }
}
