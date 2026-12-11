import BaeKit
import BaeKitViews
import SwiftUI

/// A release transfer's counts on one line, as core lists them, joined by
/// dots: the files on the move in the accent, those waiting in
/// the line's colour, those done dimmed.
struct StorageTransferCounts: View {
    @CountsBody(StorageTransferCounts.self)
    private var countsBody

    let counts: [BridgeTransferCount]

    var body: some View {
        HStack(spacing: 0) {
            ForEach(Array(counts.enumerated()), id: \.element.label.key) {
                index,
                count in
                if index > 0 {
                    Text(verbatim: FactList.separator)
                        .foregroundStyle(Theme.textSecondary)
                }
                Text(count.label.localizedLine)
                    .fontWeight(count.stage == .moving ? .semibold : .regular)
                    .foregroundStyle(style(count.stage))
            }
        }
        .countsLayout(countsBody)
    }

    private func style(_ stage: BridgeTransferStage) -> AnyShapeStyle {
        switch stage {
        case .moving: AnyShapeStyle(Theme.accent)
        case .waiting: AnyShapeStyle(.primary)
        case .done: AnyShapeStyle(Theme.textSecondary)
        }
    }
}
