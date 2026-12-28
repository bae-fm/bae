import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI

/// What the Activity button shows: its mark for what this device is doing, a
/// progress ring or pause, and the warning mark while a problem needs the
/// person. The warning shows beside the other mark, as Android draws them.
public struct IosActivityState {
    /// Core's mark, with what its ring shows.
    public enum Mark {
        case ring(RingShare)
        case pause
    }

    var mark: Mark?
    var needsAttention = false

    public init(
        mark: Mark? = nil,
        needsAttention: Bool = false
    ) {
        self.mark = mark
        self.needsAttention = needsAttention
    }

    /// Whether anything shows: with no mark and nothing wrong the bar has no
    /// button.
    var isShown: Bool { mark != nil || needsAttention }
}

/// The Activity button in a library screen's bar, by its mark for what this
/// device is doing and whether a problem needs the person. With neither the
/// bar shows no button.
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
                    marks
                        .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
                        .contentShape(.rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(Text(verbatim: localizedCoreString("core.activity.title")))
            }
        }
        .countsLayout(countsBody)
    }

    /// Core's mark and the warning mark, side by side.
    private var marks: some View {
        HStack(spacing: ThemeSpace.inline) {
            switch state.mark {
            case .ring(let share):
                IosProgressRing(share)
                    .accessibilityHidden(true)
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
