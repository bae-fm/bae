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
    /// which follows the stream each display frame, and Pause or Resume.
    case counted(count: String, bar: LatestSource<Double>, pause: IosTransferPause)
}

/// A transfer in the Activity sheet: its `label` over its bar, with the
/// count and Pause of a counted transfer. A line that opens a screen
/// (`onOpen`) ends in a chevron and opens it on a tap anywhere on the line
/// but Pause, and VoiceOver reads its words as that button, with its Pause
/// and its bar apart.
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
        line.background {
            // The line's open press lies under its words and bar, which let
            // taps through to it, and VoiceOver reads it by the line's
            // words; Pause stays a button of its own on top.
            if let onOpen {
                Button(action: onOpen) {
                    Color.clear.contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text(verbatim: FactList.joined([label, count])))
            }
        }
    }

    /// The batch's count, for a counted transfer.
    private var count: String? {
        if case .counted(let count, _, _) = progress { return count }
        return nil
    }

    private var line: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.compact) {
            HStack(spacing: ThemeSpace.related) {
                Text(verbatim: label)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .accessibilityHidden(onOpen != nil)
                    .allowsHitTesting(onOpen == nil)
                if case .counted(let count, _, let pause) = progress {
                    Text(verbatim: count)
                        .monospacedDigit()
                        .foregroundStyle(Theme.textSecondary)
                        .accessibilityHidden(onOpen != nil)
                        .allowsHitTesting(onOpen == nil)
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
                if onOpen != nil {
                    IosChevron()
                }
            }
            .themeText(.body)
            .frame(minHeight: ThemeSize.lead)
            IosFollowingBar(source: bar, thickness: Self.thickness) { $0 }
                .frame(height: Self.thickness)
                .accessibilityLabel(Text(verbatim: label))
                .allowsHitTesting(onOpen == nil)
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
