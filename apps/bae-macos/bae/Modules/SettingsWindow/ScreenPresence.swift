import AppKit
import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// Whether a pane or a sheet is on screen, which a write it started reads as
/// it fails: the pane or sheet shows the failure while it is on screen, and
/// the app's alert shows it once it has closed, as its own state then shows
/// nowhere.
@MainActor
final class ScreenPresence {
    fileprivate let anchor = WindowAnchor()

    /// A sheet that closes slides out while AppKit keeps the main thread, so
    /// no read of this runs during the slide.
    private var isOnScreen: Bool { anchor.window?.isVisible == true }

    /// Shows `failure` where the person looks: `here` shows it in the pane or
    /// sheet while that is on screen, and the app's alert shows it once it has
    /// closed.
    func show(
        _ failure: DisplayError,
        orAlertIn uiStore: UiStore,
        here: (DisplayError) -> Void
    ) {
        if isOnScreen {
            here(failure)
        }
        else {
            uiStore.showError(failure)
        }
    }
}

extension View {
    /// Records in `presence` where this view is.
    func tracksPresence(_ presence: ScreenPresence) -> some View {
        anchoring(presence.anchor)
    }
}
