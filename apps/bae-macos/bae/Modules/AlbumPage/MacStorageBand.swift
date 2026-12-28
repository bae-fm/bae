import BaeKit
import BaeKitViews
import StorageCells
import StorageManager
import SwiftUI

/// What the storage band shows of a release, from its Storage sheet's read.
struct StorageBandValues: Sendable {
    let storageState: BridgeReleaseStorageState
    let storageActions: [BridgeReleaseStorageAction]
    /// The change on its way, nil when there is none.
    let change: BridgeStorageRowStatus?
    let transitioning: Bool
    /// Why this device can't play the release, in the current locale, or nil
    /// when it can.
    let unplayableLine: String?
    let downloadStatus: BridgeReleaseDownloadStatus?
    /// The error of a failed move to This Mac, nil when none failed.
    let moveToThisDeviceError: BridgeError?
    /// The release's failed move to the cloud, nil when none failed.
    let moveFailure: BridgeMoveFailure?

    init(_ band: BridgeReleaseStorageBand) {
        storageState = band.storageState
        storageActions = band.storageActions
        change = band.change
        transitioning = band.transitioning
        unplayableLine = band.unplayableLine?.localizedLine
        downloadStatus = band.downloadStatus
        moveToThisDeviceError = band.moveToThisDeviceError
        moveFailure = band.moveFailure
    }
}

/// A release's storage: the state it rests in and at most one pill for the
/// change on its way, a notice for what needs the person, and its storage
/// actions. The pill fills as far as the release's bytes have come, through
/// native views the stream hands each new progress of the release, so moving
/// bytes run no SwiftUI update.
struct MacStorageBand: View {
    @CountsBody(MacStorageBand.self)
    private var countsBody

    let releaseId: String
    let storage: StorageBandValues
    let onAction: (BridgeReleaseStorageAction) -> Void
    let onCancelPin: () -> Void
    /// End the release's failed move to the cloud.
    let onCancelUpload: () -> Void
    let onExport: () -> Void
    let onSaveAs: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            HStack(spacing: ThemeSpace.related) {
                MacStorageState(state: storage.storageState)
                pill
            }
            if case .uploading(.waitingForFile(let missing)) = storage.change {
                MacNotice(
                    title: String(localized: "\(missing) is missing"),
                    advice: String(
                        localized: "Restore it to finish uploading."
                    ),
                    error: nil,
                    tone: .warning
                )
            }
            failure
            // Why this Mac can't play the release: the device its audio is
            // on, or its originals missing here.
            if let unplayable = storage.unplayableLine {
                Text(unplayable)
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
            }
            if !storage.transitioning {
                transferActions
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding()
        .countsLayout(countsBody)
    }

    /// The one change on its way: files uploading or waiting to upload, the
    /// release being pinned or moving to This Mac, each waiting its turn or
    /// moving. An upload held by a missing original shows as the queued upload
    /// beside the warning notice that names the file.
    @ViewBuilder
    private var pill: some View {
        if let change = storage.change {
            MacStorageChip(
                releaseId: releaseId,
                status: change,
                long: true
            )
        }
    }

    /// A move to the cloud, a pin or a move-to-this-device that failed: a
    /// danger notice whose Details opens the error. A failed move to the cloud
    /// offers its cancel here.
    @ViewBuilder
    private var failure: some View {
        if let failed = storage.moveFailure {
            MacNotice(moveFailure: failed, onCancel: onCancelUpload)
        }
        if case .failed(let error) = storage.downloadStatus {
            MacNotice(
                title: BridgeDownloadKind.pin.failedLabel,
                advice: nil,
                error: DisplayError(error)
            )
        }
        if let error = storage.moveToThisDeviceError {
            MacNotice(
                title: BridgeDownloadKind.moveToThisDevice.failedLabel,
                advice: nil,
                error: DisplayError(error)
            )
        }
    }

    /// Whether the release's pin waits its turn, which Cancel pinning ends.
    private var pinQueued: Bool {
        if case .queued = storage.downloadStatus { return true }
        return false
    }

    private var transferActions: some View {
        FlowLayout(spacing: ThemeSpace.related) {
            ForEach(storage.storageActions, id: \.self) { action in
                if action == .pin && pinQueued {
                    MacButton(
                        verbatim: BridgeReleaseStorageAction.cancelPinningLabel,
                        action: onCancelPin
                    )
                }
                else {
                    MacButton(verbatim: action.label) { onAction(action) }
                }
            }
            // Export and Save As change no state, so every release offers them.
            MacButton("Export…", action: onExport)
            MacButton("Save as…", action: onSaveAs)
        }
    }
}
