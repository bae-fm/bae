import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI

/// A transfer queue's pause button on its line: Pause, or Resume while the
/// queue is `paused`.
public struct IosTransferPause {
    let paused: Bool
    let action: () -> Void

    public init(
        paused: Bool,
        action: @escaping () -> Void
    ) {
        self.paused = paused
        self.action = action
    }
}

/// How far a transfer has come.
public enum IosTransferProgress {
    /// Work with no count and no share: a moving bar and no Pause.
    case indeterminate
    /// Work with no count, such as syncing: a bar filled to the share the
    /// stream gives, which moves while it gives none, and no Pause.
    case followed(bar: LatestSource<Double>)
    /// Work whose bar couldn't be read: an empty track, no count and no Pause.
    case unread
    /// A batch: its count, a bar filled to the share of its bytes done,
    /// which follows each value of the stream, and Pause or Resume when
    /// the queue can pause.
    case counted(count: String, bar: LatestSource<Double>, pause: IosTransferPause?)
    /// A batch whose bar is a share that changes only as its count does:
    /// its count, that share, and no Pause.
    case tallied(count: String, share: Double)
}

/// A transfer in the Activity sheet: its `label` over its bar, with the
/// count and Pause of a counted transfer. A line that opens a screen
/// (`onOpen`) ends its words in a chevron, before Pause, and opens the screen
/// on a tap anywhere on the line but Pause. VoiceOver reads its words as a
/// button, then Pause and the bar.
public struct IosTransferLine: View {
    @CountsBody(IosTransferLine.self)
    private var countsBody

    private let label: String
    private let progress: IosTransferProgress
    private let onOpen: (() -> Void)?

    /// The bar's thickness, as `IosProgress` draws its track.
    private static var thickness: CGFloat { 4 }

    public init(label: String, progress: IosTransferProgress, onOpen: (() -> Void)? = nil) {
        self.label = label
        self.progress = progress
        self.onOpen = onOpen
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(spacing: ThemeSpace.related) {
                words
                    .background {
                        if let onOpen {
                            openArea(onOpen)
                                .accessibilityLabel(Text(verbatim: spokenWords))
                        }
                    }
                    // VoiceOver reads the words before Pause, which stands
                    // taller than their text and would otherwise come first.
                    .accessibilityElement(children: .contain)
                    .accessibilitySortPriority(1)
                if let pause {
                    Button(action: pause.action) {
                        Image(systemName: pause.paused ? "play.fill" : "pause.fill")
                            .themeIcon(.medium)
                            .foregroundStyle(Theme.accent)
                            .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                            .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityLabel(pause.paused ? Text("Resume") : Text("Pause"))
                }
            }
            IosFollowingBar(source: stream, thickness: Self.thickness, name: label) {
                [share] in share ?? $0
            }
            .frame(height: Self.thickness)
            .padding(.top, ThemeSpace.compact)
            // The bar and the gap over it open the screen too. The words'
            // button is the one VoiceOver reads.
            .overlay {
                if let onOpen {
                    openArea(onOpen)
                        .accessibilityHidden(true)
                }
            }
        }
        // The sort priority orders the line's own elements.
        .accessibilityElement(children: .contain)
        .countsLayout(countsBody)
    }

    /// The label, the count and the chevron, as tall as Pause beside them.
    private var words: some View {
        HStack(spacing: ThemeSpace.related) {
            Text(verbatim: label)
                .frame(maxWidth: .infinity, alignment: .leading)
                .accessibilityHidden(onOpen != nil)
            if let count {
                Text(verbatim: count)
                    .foregroundStyle(Theme.textSecondary)
                    .accessibilityHidden(onOpen != nil)
            }
            if onOpen != nil {
                IosChevron()
            }
        }
        // The style pads each line to its line height, inside the row's.
        .themeText(.body)
        .frame(minHeight: pause == nil ? ThemeSize.lead : ThemeSize.hitTarget)
    }

    /// A clear button over the area it is given, which opens the screen.
    private func openArea(_ onOpen: @escaping () -> Void) -> some View {
        Button(action: onOpen) {
            Color.clear.contentShape(.rect)
        }
        .buttonStyle(.plain)
    }

    /// What VoiceOver reads for the words as a button: the label, then the
    /// count of a transfer that has one.
    private var spokenWords: String {
        count.map { "\(label) \($0)" } ?? label
    }

    /// The count at the end of the words; nil for a transfer with none.
    private var count: String? {
        switch progress {
        case .indeterminate, .followed, .unread: nil
        case .counted(let count, _, _), .tallied(let count, _): count
        }
    }

    /// The queue's Pause or Resume; nil for a transfer that cannot pause.
    private var pause: IosTransferPause? {
        switch progress {
        case .indeterminate, .followed, .unread, .tallied: nil
        case .counted(_, _, let pause): pause
        }
    }

    /// The stream the bar follows; nil for a bar with none.
    private var stream: LatestSource<Double>? {
        switch progress {
        case .indeterminate, .unread, .tallied: nil
        case .followed(let bar), .counted(_, let bar, _): bar
        }
    }

    /// The share a bar with no stream shows; nil with no stream draws a
    /// moving bar.
    private var share: Double? {
        switch progress {
        case .indeterminate, .followed, .counted: nil
        case .unread: 0
        case .tallied(_, let share): share
        }
    }
}
