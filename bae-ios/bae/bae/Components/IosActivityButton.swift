import BaeKit
import SwiftUI

/// What the sync queue does, as the Activity button shows it.
enum IosActivityState {
    /// Bytes move: a spinner.
    case moving
    /// A problem needs the person: the warning mark.
    case attention
    /// A queue is held and no bytes move: pause.
    case paused
}

/// The Activity button in a library screen's bar, by what the sync queue
/// does. With nothing moving or held the bar shows no button.
struct IosActivityButton: View {
    private let state: IosActivityState
    private let action: () -> Void

    init(_ state: IosActivityState, action: @escaping () -> Void) {
        self.state = state
        self.action = action
    }

    var body: some View {
        Button(action: action) {
            Group {
                switch state {
                case .moving:
                    IosSpinner()
                case .attention:
                    StatusGlyph(.warning).themeIcon(.large)
                case .paused:
                    Image(systemName: "pause.fill").themeIcon(.large)
                }
            }
            .frame(minWidth: ThemeSize.hitTarget, minHeight: ThemeSize.hitTarget)
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityLabel(Text(verbatim: localizedCoreString("core.activity.title")))
    }
}
