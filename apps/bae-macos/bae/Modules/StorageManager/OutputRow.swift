import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI

/// One output-queue row: album title, file count, size, the preset name for a
/// save, a state chip, and a cancel button.
struct OutputRow: View {
    @CountsBody(OutputRow.self)
    private var countsBody

    let op: BridgeOutputOp
    /// The moment the list words the row's queued time against.
    let now: Date
    /// The percent of the export, which the stream hands a native label
    /// beside the state chip while the export runs.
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

            stateChip
        } below: {
            EmptyView()
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var stateChip: some View {
        switch op.state {
        case .queued:
            queuedChip
        case .active:
            HStack(spacing: ThemeSpace.inline) {
                activeChip
                StreamLabel(stream: .exportPercent(percent))
            }
        case .failed(let error):
            StatusChip(
                "Failed",
                tone: .danger,
                symbol: StatusTone.danger.symbol
            )
            .help(error)
        }
    }

    /// What the entry waits to do: export, or save.
    @ViewBuilder
    private var queuedChip: some View {
        switch op.kind {
        case .export: StatusChip("Queued to export", symbol: "clock")
        case .save: StatusChip("Queued to save", symbol: "clock")
        }
    }

    @ViewBuilder
    private var activeChip: some View {
        switch op.kind {
        case .export:
            StatusChip(
                "Exporting",
                tone: .accent,
                symbol: "square.and.arrow.up.fill"
            )
        case .save:
            StatusChip(
                "Saving",
                tone: .accent,
                symbol: "square.and.arrow.down.fill"
            )
        }
    }
}
