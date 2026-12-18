import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// What the Activity button shows: the sync queue's mark, a spinner while
/// bytes move or pause while a queue is held, and the warning mark while a
/// problem needs the person. The warning shows beside the queue's mark, as
/// Android draws them.
public struct IosActivityState {
    /// What the sync queue does.
    public enum Queue {
        /// Bytes move: a spinner.
        case moving
        /// A queue is held and no bytes move: pause.
        case paused
    }

    var queue: Queue?
    var needsAttention = false

    public init(
        queue: Queue? = nil,
        needsAttention: Bool = false
    ) {
        self.queue = queue
        self.needsAttention = needsAttention
    }

    /// Whether anything shows: with nothing moving, held or wrong the bar
    /// has no button.
    var isShown: Bool { queue != nil || needsAttention }
}

/// The Activity button in a library screen's bar, by what the sync queue
/// does and whether a problem needs the person. With nothing moving, held or
/// wrong the bar shows no button.
public struct IosActivityButton: View {
    @CountsBody(IosActivityButton.self)
    private var countsBody

    private let state: IosActivityState
    private let action: () -> Void

    public init(_ state: IosActivityState, action: @escaping () -> Void) {
        self.state = state
        self.action = action
    }

    public var body: some View {
        Group {
            if state.isShown {
                Button(action: action) {
                    // The marks, unseen, give the button their width: a clear
                    // colour would take all the width the bar has to spare.
                    marks
                        .hidden()
                        .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text(verbatim: localizedCoreString("core.activity.title")))
                // VoiceOver reads the button before its spinner.
                .accessibilitySortPriority(1)
                // What the button shows is drawn over it, so a spinner is its
                // own element beside the button, as the board lists it.
                .overlay {
                    marks.allowsHitTesting(false)
                }
                // The button and its spinner read together, before the bar's
                // other buttons, as the board lists them; read by position, the
                // spinner would come after them.
                .accessibilityElement(children: .contain)
            }
        }
        .countsLayout(countsBody)
    }

    /// The queue's mark and the warning mark, side by side.
    private var marks: some View {
        HStack(spacing: ThemeSpace.inline) {
            switch state.queue {
            case .moving:
                IosSpinner()
            case .paused:
                Image(systemName: "pause.fill")
                    .themeIcon(.large)
                    .foregroundStyle(Theme.accent)
                    .accessibilityHidden(true)
            case nil:
                EmptyView()
            }
            if state.needsAttention {
                StatusGlyph(.warning)
                    .themeIcon(.large)
                    .accessibilityHidden(true)
            }
        }
    }
}
