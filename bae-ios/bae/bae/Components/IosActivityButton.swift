import BaeKit
import SwiftUI

/// What the Activity button shows: the sync queue's mark, a spinner while
/// bytes move or pause while a queue is held, and the warning mark while a
/// problem needs the person. The warning shows beside the queue's mark, as
/// Android draws them.
struct IosActivityState: Equatable {
    /// What the sync queue does.
    enum Queue {
        /// Bytes move: a spinner.
        case moving
        /// A queue is held and no bytes move: pause.
        case paused
    }

    var queue: Queue?
    var needsAttention = false

    /// Whether anything shows: with nothing moving, held or wrong the bar
    /// has no button.
    var isShown: Bool { queue != nil || needsAttention }
}

/// The Activity button in a library screen's bar, by what the sync queue
/// does and whether a problem needs the person. With nothing moving, held or
/// wrong the bar shows no button.
struct IosActivityButton: View {
    private let state: IosActivityState
    private let action: () -> Void

    init(_ state: IosActivityState, action: @escaping () -> Void) {
        self.state = state
        self.action = action
    }

    var body: some View {
        if state.isShown {
            Button(action: action) {
                HStack(spacing: ThemeSpace.inline) {
                    switch state.queue {
                    case .moving:
                        IosSpinner()
                    case .paused:
                        Image(systemName: "pause.fill").themeIcon(.large)
                    case nil:
                        EmptyView()
                    }
                    if state.needsAttention {
                        StatusGlyph(.warning).themeIcon(.large)
                    }
                }
                .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                .contentShape(.rect)
            }
            .buttonStyle(.plain)
            .accessibilityLabel(Text(verbatim: localizedCoreString("core.activity.title")))
        }
    }
}
