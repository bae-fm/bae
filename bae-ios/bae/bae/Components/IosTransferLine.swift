import BaeKit
import SwiftUI

/// A transfer queue's pause button on its line: Pause, or Resume while the
/// queue is `paused`.
struct IosTransferPause {
    let paused: Bool
    let action: () -> Void
}

/// How far a transfer has come.
enum IosTransferProgress {
    /// Work with no count, such as syncing: a moving bar and no Pause.
    case indeterminate
    /// A batch: its count, a bar filled to the share of its bytes done,
    /// which follows the stream each display frame, and Pause or Resume when
    /// the queue can pause.
    case counted(count: String, bar: LatestSource<Double>, pause: IosTransferPause?)
}

/// A transfer in the Activity sheet: its `label` over its bar, with the
/// count and Pause of a counted transfer. A line that opens a screen
/// (`onOpen`) ends in a chevron and opens it on a tap anywhere on the line
/// but Pause, and VoiceOver reads its words as a button.
struct IosTransferLine: View {
    private let label: String
    private let progress: IosTransferProgress
    private let onOpen: (() -> Void)?

    /// The bar's thickness, as `IosProgress` draws its track.
    private static var thickness: CGFloat { 4 }

    init(label: String, progress: IosTransferProgress, onOpen: (() -> Void)? = nil) {
        self.label = label
        self.progress = progress
        self.onOpen = onOpen
    }

    var body: some View {
        if let onOpen {
            // A tap anywhere on the line but Pause opens: a button behind the
            // line, which VoiceOver reads as the line's words, with Pause and
            // the bar their own elements in front of it.
            line
                .background {
                    Button(action: onOpen) {
                        Color.clear.contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(Text(verbatim: spokenLine))
                    // VoiceOver reads the line first, then its Pause and bar.
                    .accessibilitySortPriority(1)
                }
                .accessibilityElement(children: .contain)
        }
        else {
            line
        }
    }

    /// What VoiceOver reads for the line as a button: the label, then the
    /// count of a counted transfer.
    private var spokenLine: String {
        guard case .counted(let count, _, _) = progress else { return label }
        return "\(label) \(count)"
    }

    private var line: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            HStack(spacing: ThemeSpace.related) {
                Text(verbatim: label)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .accessibilityHidden(onOpen != nil)
                if case .counted(let count, _, let pause) = progress {
                    Text(verbatim: count)
                        .monospacedDigit()
                        .foregroundStyle(Theme.textSecondary)
                        .accessibilityHidden(onOpen != nil)
                    if let pause {
                        Button(action: pause.action) {
                            Image(systemName: pause.paused ? "play.fill" : "pause.fill")
                                .themeIcon(.medium)
                                .foregroundStyle(Theme.accent)
                                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.lead)
                                .contentShape(.rect)
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(pause.paused ? Text("Resume") : Text("Pause"))
                    }
                }
                if onOpen != nil {
                    IosChevron()
                }
            }
            .themeText(.body)
            .frame(minHeight: ThemeSize.lead)
            IosFollowingBar(source: bar, thickness: Self.thickness, name: label) { $0 }
                .frame(height: Self.thickness)
        }
    }

    /// The bar's stream; nil draws a moving bar.
    private var bar: LatestSource<Double>? {
        switch progress {
        case .indeterminate: nil
        case .counted(_, let bar, _): bar
        }
    }
}
