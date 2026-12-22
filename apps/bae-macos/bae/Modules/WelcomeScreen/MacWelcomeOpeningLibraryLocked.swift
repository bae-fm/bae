import BaeKit
import BaeKitViews
import MacComponents
import SwiftUI

/// Shown while the keychain refuses the library's key because the Mac is
/// locked; `AppDelegate` retries on unlock, and the button retries by hand.
public struct MacWelcomeOpeningLibraryLocked: View {
    @CountsBody(MacWelcomeOpeningLibraryLocked.self)
    private var countsBody

    let onRetry: () -> Void

    public init(
        onRetry: @escaping () -> Void
    ) {
        self.onRetry = onRetry
    }

    public var body: some View {
        // Core's sentence for this failure, as every surface shows it.
        MacStep(
            String(localized: "Library locked"),
            text: BridgeErrorCategory.keyringLocked.localizedLine
        ) {
            MacStepActions {
                MacButton("Try again", kind: .primary, action: onRetry)
                    .keyboardShortcut(.defaultAction)
            }
        }
        .countsLayout(countsBody)
    }
}
