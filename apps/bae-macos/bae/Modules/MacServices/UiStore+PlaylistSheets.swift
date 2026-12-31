import BaeKit
import Foundation
import OSLog

private let logger = Logger.bae("UiStore")

extension UiStore {
    /// Open the New playlist sheet, whose playlist starts with the tracks
    /// `sheet` holds.
    public func presentNewPlaylist(_ sheet: NewPlaylistSheetState) {
        newPlaylistSheet = sheet
    }

    /// Open the Edit playlist sheet of the open playlist.
    public func presentEditPlaylist(_ sheet: EditPlaylistSheetState) {
        editPlaylistSheet = sheet
    }

    /// Start the write of the playlist sheet `sheetId`, which is at `sheet`,
    /// and drop the error of its last one. `false` when that sheet is gone or
    /// its write runs already, and the caller then starts none.
    public func startPlaylistWrite<Sheet: PlaylistSheet>(
        of sheetId: UUID,
        in sheet: ReferenceWritableKeyPath<UiStore, Sheet?>
    ) -> Bool {
        guard let state = self[keyPath: sheet], state.id == sheetId,
            !state.write.isRunning
        else {
            logger.debug(
                "Playlist sheet \(sheetId) is gone or writes; starting no write"
            )
            return false
        }
        self[keyPath: sheet]?.write = .writing
        return true
    }

    /// Show `error`, why the creation from the New playlist sheet `sheetId`
    /// failed, in that sheet while it is up, and in an alert once it is gone.
    @MainActor
    public func showNewPlaylistFailure(
        _ error: any Error,
        of sheetId: UUID
    ) {
        show(error, of: sheetId, in: \.newPlaylistSheet)
    }

    /// Close the Edit playlist sheet `sheetId`, when it is still the one up.
    public func closeEditPlaylist(_ sheetId: UUID) {
        if editPlaylistSheet?.id == sheetId { editPlaylistSheet = nil }
    }

    /// Show `error`, why a save from the Edit playlist sheet `sheetId` failed,
    /// in that sheet while it is up, and in an alert once it is gone.
    @MainActor
    public func showEditPlaylistFailure(
        _ error: any Error,
        of sheetId: UUID
    ) {
        show(error, of: sheetId, in: \.editPlaylistSheet)
    }

    /// Show `error` in the sheet at `sheet` while it is the sheet `sheetId`,
    /// and in an alert once that one is gone.
    @MainActor
    private func show<Sheet: PlaylistSheet>(
        _ error: any Error,
        of sheetId: UUID,
        in sheet: ReferenceWritableKeyPath<UiStore, Sheet?>
    ) {
        if self[keyPath: sheet]?.id == sheetId {
            self[keyPath: sheet]?.write = .editing(error: DisplayError(error))
        }
        else {
            showError(error)
        }
    }
}

// MARK: - Playlist sheets

/// A playlist sheet's state, which says where the sheet's write is.
public protocol PlaylistSheet: Identifiable where ID == UUID {
    var write: PlaylistSheetWrite { get set }
}

extension NewPlaylistSheetState: PlaylistSheet {}
extension EditPlaylistSheetState: PlaylistSheet {}
