import BaeKit
import BaeKitStore
import BaeKitViews
import MacServices
import SwiftUI

/// The Storage column: one word of what core says the row's storage shows,
/// with no icon. Every state that stands still is a plain word in the row's
/// text: Local, Pinned and the library's home at rest (Cloud, or the name of
/// the computer that keeps the library), This Mac on the Mac that keeps the
/// library, the device that alone has the audio, Queued for a change that has
/// not started, and, in their tone's colour, Error for a failure, Missing or
/// Changed for an original this Mac can't read, and Waiting for an upload or a
/// pin that needs an original; the tooltip says which and why.
/// Only a release whose files upload, pin or move to This Mac shows a chip,
/// filled by the share of bytes bae has transferred.
///
/// With `long`, which a release's Storage sheet passes, a change on its way
/// names what it does: Queued to upload, Queued to pin, Queued to move to
/// This Mac as words, and Moving to This Mac… as a chip. A release whose upload
/// waits on a missing original shows Queued to upload, beside the notice that
/// names the file.
public struct MacStorageChip: View {
    @CountsBody(MacStorageChip.self)
    private var countsBody

    @Environment(\.libraryHome)
    private var home

    let releaseId: String
    let status: BridgeStorageRowStatus
    var long = false

    public init(
        releaseId: String,
        status: BridgeStorageRowStatus,
        long: Bool = false
    ) {
        self.releaseId = releaseId
        self.status = status
        self.long = long
    }

    public var body: some View {
        Group {
            switch status {
            case .downloadFailed(let error), .moveToThisDeviceFailed(let error):
                StorageWord("Error", tone: .danger)
                    .help(error.localizedDescription)
            case .moveFailed(let fileName):
                StorageWord("Error", tone: .danger)
                    .help(
                        String(
                            localized:
                                "Could not move: \(fileName) changed after you imported it."
                        )
                    )
            case .uploading(.waitingForFile(let fileName)) where !long:
                StorageWord("Waiting", tone: .warning)
                    .help(String(localized: "Waiting for \(fileName)"))
            case .uploading(.sending):
                StorageUploadingChipContainer(releaseId: releaseId)
            case .uploading(.queued), .uploading(.waitingForFile):
                if long {
                    StorageWord(verbatim: BridgeUploadStep.queued.phaseText)
                }
                else {
                    StorageWord("Queued")
                }
            case .pinning(.queued):
                queuedDownload(.pin)
            case .movingToThisDevice(.queued):
                queuedDownload(.moveToThisDevice)
            case .pinning(.running):
                StoragePinningChipContainer(releaseId: releaseId)
            case .movingToThisDevice(.running):
                StorageMovingToThisDeviceChipContainer(
                    releaseId: releaseId,
                    label: long
                        ? Text(
                            verbatim: BridgeReleaseStorageAction
                                .moveToThisDevice
                                .transferLabel
                        )
                        : Text("Moving")
                )
            case .waitingToPin(let original):
                StorageWord("Waiting", tone: .warning)
                    .help(original.localizedLine)
            case .onThisComputer(unavailable: let unavailable?):
                StorageWord(
                    verbatim: unavailable.problem.localizedWord,
                    tone: .warning
                )
                .help(unavailable.fileName)
            case .onThisComputer(unavailable: nil):
                StorageWord("This Mac")
            case .onOtherDevice(let device):
                StorageWord(verbatim: device.localizedLine)
            case .onOneDevice:
                StorageWord("Local")
            case .pinned:
                StorageWord("Pinned")
            case .inStorage:
                StorageWord(verbatim: home.name)
            }
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private func queuedDownload(_ kind: BridgeDownloadKind) -> some View {
        if long {
            StorageWord(verbatim: kind.queuedLabel)
        }
        else {
            StorageWord("Queued")
        }
    }
}

/// A storage state that stands still, as a word in the row's text: primary
/// text, or a problem's tone colour, in the cell text role.
private struct StorageWord: View {
    @CountsBody(StorageWord.self)
    private var countsBody

    let text: Text
    let tone: StatusTone?

    init(_ key: LocalizedStringKey, tone: StatusTone? = nil) {
        text = Text(key)
        self.tone = tone
    }

    init(verbatim string: String, tone: StatusTone? = nil) {
        text = Text(verbatim: string)
        self.tone = tone
    }

    var body: some View {
        text
            .themeText(.cell)
            .lineLimit(1)
            .foregroundStyle(tone?.color ?? Theme.textPrimary)
            .countsLayout(countsBody)
    }
}

/// An uploading release's chip, filled as far as the release's upload has
/// come while any file is being sent.
struct StorageUploadingChipContainer: View {
    @CountsBody(StorageUploadingChipContainer.self)
    private var countsBody

    let releaseId: String
    @Environment(OutboxStore.self)
    private var outboxStore

    var body: some View {
        StorageProgressChip(
            label: "Uploading",
            fill: .upload(outboxStore.uploadProgress(forRelease: releaseId))
        )
        .countsLayout(countsBody)
    }
}

/// A pinning release's chip, filled as far as the release's download has
/// come; a release still waiting its turn has moved nothing.
struct StoragePinningChipContainer: View {
    @CountsBody(StoragePinningChipContainer.self)
    private var countsBody

    let releaseId: String
    @Environment(DownloadStore.self)
    private var downloadStore

    var body: some View {
        StorageProgressChip(
            label: "Pinning",
            fill: .pin(downloadStore.downloadProgress(forRelease: releaseId))
        )
        .countsLayout(countsBody)
    }
}

/// A release moving to This Mac's chip, filled as far as its files have
/// downloaded into the person's folder.
struct StorageMovingToThisDeviceChipContainer: View {
    @CountsBody(StorageMovingToThisDeviceChipContainer.self)
    private var countsBody

    let releaseId: String
    let label: Text
    @Environment(DownloadStore.self)
    private var downloadStore

    var body: some View {
        StorageProgressChip(
            text: label,
            fill: .moveToThisDevice(
                downloadStore.moveToThisDeviceProgress(forRelease: releaseId)
            )
        )
        .countsLayout(countsBody)
    }
}
