import BaeKit
import BaeKitStore
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// Shows the pictures that core reads for a library release or a candidate,
/// each source in a section of its own, and the catalog lookup whose pictures
/// core stores.
public struct MacAlbumChangeCover: View {
    @CountsBody(MacAlbumChangeCover.self)
    private var countsBody

    /// The cover the owner has now, which the sheet can't pick again; `nil`
    /// where the gallery shows the saved cover itself.
    let selectedCover: BridgeCoverSelection?
    /// The lightbox's image as it loads, owned by whoever shows the sheet.
    let lightboxLoad: LightboxImageLoad
    let onFindRelease: (() -> Void)?
    let onSelect: (BridgeCoverSelection) async throws -> Void
    let onDone: () -> Void
    /// Whether the sheet opens on the lightbox at its focused picture.
    private let opensOnLightbox: Bool

    @State
    private var state: CoverPickerState
    @State
    private var covers: CoverGalleryState
    @State
    private var presence = ScreenPresence()
    @Environment(UiStore.self)
    private var uiStore

    public init(
        owner: CoverGalleryOwner,
        opensOn focus: BridgeCoverKey? = nil,
        selectedCover: BridgeCoverSelection? = nil,
        lightboxLoad: LightboxImageLoad,
        counting unanswered: UnansweredCount?,
        onFindRelease: (() -> Void)? = nil,
        refreshCovers: @escaping () async throws -> Void,
        onSelect: @escaping (BridgeCoverSelection) async throws -> Void,
        onDone: @escaping () -> Void
    ) {
        self.selectedCover = selectedCover
        self.lightboxLoad = lightboxLoad
        self.onFindRelease = onFindRelease
        self.onSelect = onSelect
        self.onDone = onDone
        opensOnLightbox = focus != nil
        _state = State(initialValue: CoverPickerState(counting: unanswered))
        let covers = CoverGalleryState(
            owner: owner,
            focus: focus,
            refresh: refreshCovers,
            counting: unanswered
        )
        _covers = State(initialValue: covers)
    }

    public var body: some View {
        MacCoverGallery(
            content: covers.content,
            onFocus: { covers.focus($0) },
            selectedCover: selectedCover,
            lightboxLoad: lightboxLoad,
            showsLightbox: opensOnLightbox,
            isLookingUp: covers.isRefreshing,
            lookupFailure: covers.failure,
            isSaving: state.isSaving,
            error: state.error ?? covers.readFailure,
            onRetry: { covers.retry() },
            onFindRelease: onFindRelease,
            onSelect: { selection in
                let (presence, uiStore) = (presence, uiStore)
                state.save(
                    { try await onSelect(selection) },
                    report: { failure, here in
                        presence.show(failure, orAlertIn: uiStore, here: here)
                    },
                    onSaved: onDone
                )
            },
            onDone: onDone
        )
        .readTask {
            await covers.open()
        }
        .onDisappear { covers.cancel() }
        .tracksPresence(presence, inSheetOf: uiStore)
        .countsLayout(countsBody)
    }
}
