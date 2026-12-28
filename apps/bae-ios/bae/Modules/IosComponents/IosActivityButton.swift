import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

/// What the Activity button shows: core's mark for what this device is doing,
/// a spinner or pause, and the warning mark while a problem needs the person.
/// The warning shows beside the other mark, as Android draws them.
public struct IosActivityState {
    var mark: BridgeActivityMark?
    var needsAttention = false

    public init(
        mark: BridgeActivityMark? = nil,
        needsAttention: Bool = false
    ) {
        self.mark = mark
        self.needsAttention = needsAttention
    }

    /// Whether anything shows: with no mark and nothing wrong the bar has no
    /// button.
    var isShown: Bool { mark != nil || needsAttention }
}

/// The Activity button in a library screen's bar, by core's mark for what
/// this device is doing and whether a problem needs the person. With neither
/// the bar shows no button.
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

    /// Core's mark and the warning mark, side by side.
    private var marks: some View {
        HStack(spacing: ThemeSpace.inline) {
            switch state.mark {
            case .spinner:
                IosSpinner()
            case .pause:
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
