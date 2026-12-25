import BaeKit
import BaeKitServices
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

    /// The lightbox's image as it loads, owned by whoever shows the sheet.
    let lightboxLoad: LightboxImageLoad
    let onFindRelease: (() -> Void)?
    private let findReleaseEnabled: Reading<Bool>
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
        lightboxLoad: LightboxImageLoad,
        counting unanswered: UnansweredCount?,
        changeTasks: ChangeTasks,
        onFindRelease: (() -> Void)? = nil,
        findReleaseEnabled: Reading<Bool> = .value(true),
        refreshCovers: @escaping () async throws -> Void,
        onSelect: @escaping (BridgeCoverSelection) async throws -> Void,
        onDone: @escaping () -> Void
    ) {
        self.lightboxLoad = lightboxLoad
        self.onFindRelease = onFindRelease
        self.findReleaseEnabled = findReleaseEnabled
        self.onSelect = onSelect
        self.onDone = onDone
        opensOnLightbox = focus != nil
        _state = State(
            initialValue: CoverPickerState(
                counting: unanswered,
                changeTasks: changeTasks
            )
        )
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
            lightboxLoad: lightboxLoad,
            showsLightbox: opensOnLightbox,
            isLookingUp: covers.isRefreshing,
            lookupFailure: covers.failure,
            isSaving: state.isSaving,
            error: state.error ?? covers.readFailure,
            readFailures: covers.readFailures,
            onRetry: { covers.retry() },
            onFindRelease: onFindRelease,
            findReleaseEnabled: findReleaseEnabled,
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
