import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI

/// One output-queue row: album title, file count, size, the preset name for a
/// save, what the entry waits to do or does, and a cancel button. A failed
/// entry has a notice under it in place of the state.
struct MacOutputRow: View {
    @CountsBody(MacOutputRow.self)
    private var countsBody

    let op: BridgeOutputOp
    /// The moment the list words the row's queued time against.
    let now: Date
    /// The percent of the export, which the stream hands a native label
    /// beside the state's words while the export runs.
    let percent: LatestSource<UInt8>
    let onCancel: () -> Void

    private var filesText: String {
        BridgeQueuedRelease.filesText(
            fileCount: op.fileCount,
            totalSize: op.totalSize
        )
    }

    private var presetName: String? {
        if case .save(let name) = op.kind { return name }
        return nil
    }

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
            icon: "square.and.arrow.up",
            queued: .init(createdAt: op.createdAt, now: now),
            cancel: .init(help: "Cancel this export", action: onCancel)
        ) {
            Text(op.titleText)
                .lineLimit(1)

            Text(verbatim: FactList.joined([filesText, presetName]))
                .themeText(.detail)
                .monospacedDigit()
                .foregroundStyle(Theme.textSecondary)

            if let stateWords {
                // The stream label's words start its inset in from its
                // edge, which the gap before it leaves out.
                HStack(spacing: ThemeSpace.inline - StreamLabel.inset) {
                    Text(stateWords)
                        .themeText(.detail)
                    if case .active = op.state {
                        StreamLabel(
                            stream: .exportPercent(percent),
                            text: .detail
                        )
                    }
                }
                .foregroundStyle(Theme.textSecondary)
            }
        } below: {
            failureNotice
        }
    }

    /// What the entry waits to do or does; a failed one says so in its notice.
    private var stateWords: LocalizedStringKey? {
        switch (op.state, op.kind) {
        case (.queued, .export): "Queued to export"
        case (.queued, .save): "Queued to save"
        case (.active, .export): "Exporting"
        case (.active, .save): "Saving"
        case (.failed, _): nil
        }
    }

    /// The notice of a failed entry, which stays in the queue until it is
    /// cancelled.
    @ViewBuilder
    private var failureNotice: some View {
        if case .failed(let error) = op.state {
            MacNotice(
                title: String(localized: "Export failed"),
                advice: localizedCoreString("ui.storage.export_retry"),
                error: DisplayError(line: error),
                look: .quiet,
                action: ErrorAction("Cancel this export", perform: onCancel),
                buttons: .below
            )
        }
    }
}
