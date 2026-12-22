import AppKit
import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// Whether a pane or a sheet is on screen, which a write it started reads as
/// it fails: the pane or sheet shows the failure while it is on screen, and
/// the app's alert shows it once it has started to close, as its own state
/// then shows nowhere.
@MainActor
final class ScreenPresence {
    fileprivate let anchor = WindowAnchor()
    /// Whether the state that presents the pane or sheet still presents it.
    fileprivate var isPresented: @MainActor () -> Bool = { false }

    /// A way of closing that changes what is presented does so before the
    /// view leaves its window, and a window that closes changes only the
    /// window, so a screen is on screen while both hold.
    private var isOnScreen: Bool {
        isPresented() && anchor.window?.isVisible == true
    }

    /// Shows `failure` where the person looks: `here` shows it in the pane or
    /// sheet while that is on screen, and the app's alert shows it once it has
    /// started to close.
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
    /// Records in `presence` where this view is, and `isPresented`, which
    /// reads the state that presents it: the pane the window is on, or the
    /// item a sheet is presented over.
    func tracksPresence(
        _ presence: ScreenPresence,
        while isPresented: @escaping @MainActor () -> Bool
    ) -> some View {
        anchoring(presence.anchor)
            .onAppear { presence.isPresented = isPresented }
    }
}
