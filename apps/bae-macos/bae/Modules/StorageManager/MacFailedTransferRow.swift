import BaeKit
import BaeKitViews
import StorageCells
import SwiftUI

/// A transfer that stopped, at the top of the Storage Manager's inspector:
/// the release's title, file count and size, and a cancel button, with a
/// notice under them. A pin and a release moving to This Mac read alike but
/// for their words; the notice of a failed download says why and offers
/// Retry, which queues every failed download again. A pin that waits for an
/// original on the computer that keeps the library names the file and that
/// computer, and offers Retry. An upload held by a
/// missing original names the file and offers Restore source file…, which
/// opens a sheet that says to put the file back. A move to the
/// cloud that failed because a file's original changed names the file and
/// offers Details and Cancel upload, which ends the move.
struct MacFailedTransferRow: View {
    @CountsBody(MacFailedTransferRow.self)
    private var countsBody

    /// What the row shows.
    enum Entry {
        /// A pin or a move to This Mac that failed, or a pin that waits for
        /// an original.
        case download(BridgeDownloadOp, onRetry: () -> Void)
        /// An upload that waits for the file `missing`, whose original is
        /// gone, with the release's album title and its files' count and
        /// size; `onRestore` opens the sheet about that file, which the row
        /// does not present, since the row goes once the upload stops
        /// waiting.
        case uploadWaiting(
            title: String,
            fileCount: UInt64,
            totalSize: UInt64,
            missing: String,
            onRestore: () -> Void
        )
        /// A move to the cloud that failed, with the release's album title
        /// and its files' count and size.
        case moveFailed(
            title: String,
            fileCount: UInt64,
            totalSize: UInt64,
            failure: BridgeMoveFailure
        )
    }

    @Environment(\.libraryHome)
    private var home

    let entry: Entry
    let onCancel: () -> Void

    var body: some View {
        VStack(spacing: 0) {
            row
            // The line the preview's row draws under itself.
            MacDivider()
        }
        .countsLayout(countsBody)
    }

    private var row: some View {
        QueueRow(
            icon: icon,
            cancel: .init(help: "Cancel", action: onCancel)
        ) {
            HStack(
                alignment: .firstTextBaseline,
                spacing: ThemeSpace.related
            ) {
                Text(title)
                    .lineLimit(1)

                Text(detail)
                    .themeText(.cell)
                    .monospacedDigit()
                    .foregroundStyle(Theme.textSecondary)
            }
        } below: {
            notice
        }
    }

    private var icon: String {
        switch entry {
        case .download(let op, _): op.kind == .pin ? "pin" : "folder"
        case .uploadWaiting, .moveFailed: "arrow.up"
        }
    }

    private var title: String {
        switch entry {
        case .download(let op, _): op.titleText
        case .uploadWaiting(let title, _, _, _, _): title
        case .moveFailed(let title, _, _, _): title
        }
    }

    private var detail: String {
        switch entry {
        case .download(let op, _):
            op.detailText
        case .uploadWaiting(_, let fileCount, let totalSize, _, _),
            .moveFailed(_, let fileCount, let totalSize, _):
            BridgeQueuedRelease.filesText(
                fileCount: fileCount,
                totalSize: totalSize
            )
        }
    }

    /// The notice of the failed download, the waiting pin, the waiting upload
    /// or the failed move, under the row.
    @ViewBuilder
    private var notice: some View {
        switch entry {
        case .download(let op, let onRetry):
            switch op.state {
            case .failed(let error):
                MacNotice(
                    title: op.kind.failedLabel,
                    advice: nil,
                    error: DisplayError(error),
                    look: .quiet,
                    action: ErrorAction(perform: onRetry)
                )
            case .waiting(let original):
                MacNotice(
                    title: BridgeAwaitedOriginal.waitingTitle,
                    advice: original.localizedLine,
                    error: nil,
                    tone: .warning,
                    look: .quiet,
                    action: ErrorAction(perform: onRetry)
                )
            case .queued, .active: EmptyView()
            }
        case .uploadWaiting(_, _, _, let missing, let onRestore):
            MacNotice(
                title: String(localized: "Waiting for a file"),
                advice: Self.absence(of: missing),
                error: nil,
                tone: .warning,
                look: .quiet,
                action: ErrorAction(
                    "Restore source file…",
                    perform: onRestore
                ),
                buttons: .below
            )
        case .moveFailed(_, _, _, let failure):
            MacNotice(
                moveFailure: failure,
                home: home,
                look: .quiet,
                onCancel: onCancel
            )
        }
    }

    /// What the waiting upload's notice says of the file `missing`.
    static func absence(of missing: String) -> String {
        String(localized: "\(missing) is no longer where you imported it from.")
    }
}
