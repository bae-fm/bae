import BaeKit
import BaeKitViews
import SwiftUI

/// One running transfer queue: its glyph, how fast it goes, or how far
/// for exports, which count percent rather than bytes, or in the rate's place
/// what holds the queue back, and the button that pauses it, or resumes it
/// while paused.
struct MacTransferQueueRate<Progress: View>: View {
    @CountsBody(MacTransferQueueRate.self)
    private var countsBody

    let queue: StorageQueueKind
    let paused: Bool
    /// What holds the queue back, in words.
    let hold: String?
    @ViewBuilder
    let progress: () -> Progress

    var body: some View {
        // The board spaces the glyph, the rate and the button alike.
        HStack(spacing: ThemeSpace.compact) {
            glyph
                .themeIcon(.small)
                .frame(width: 11, height: 11)
            // The text role pads a text line's baseline, so only the texts
            // take it; the glyphs and the button centre on the line.
            if let hold {
                Text(hold)
                    .themeText(.body)
            }
            else {
                progress()
                    .monospacedDigit()
                    .themeText(.body)
            }
            QueuePauseButton(queue: queue, paused: paused, placement: .footer)
        }
        .lineLimit(1)
        .foregroundStyle(Theme.textSecondary)
        // A narrow table keeps each queue's rate whole on one line; the
        // release count and total give way instead.
        .fixedSize()
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var glyph: some View {
        switch queue {
        case .uploads:
            Image(systemName: "arrow.up")
                .foregroundStyle(Theme.accent)
                .accessibilityLabel(Text("Uploads"))
        case .downloads:
            Image(systemName: "arrow.down")
                .foregroundStyle(Theme.accent)
                .accessibilityLabel(Text("Downloads"))
        case .outputs:
            Image(systemName: "square.and.arrow.up")
                .accessibilityLabel(Text("Exports"))
        }
    }
}
