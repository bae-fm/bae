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
    /// Whether the window is still on the pane's page and, for a sheet, the
    /// pane still presents it.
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
    /// Records in `presence` where this view is and what presents it: the
    /// Settings pane it is on, and `isPresented`, which a sheet over the pane
    /// gives to read the state that presents it. A view outside a pane is
    /// presented as `isPresented` says.
    func tracksPresence(
        _ presence: ScreenPresence,
        while isPresented: @escaping @MainActor () -> Bool = { true }
    ) -> some View {
        modifier(
            PresenceTracking(presence: presence, isPresented: isPresented)
        )
    }
}

/// Reads the pane and the window's navigation where the screen is, so a change
/// of page runs no body of the screen.
private struct PresenceTracking: ViewModifier {
    let presence: ScreenPresence
    let isPresented: @MainActor () -> Bool

    @Environment(\.settingsPage)
    private var page
    @Environment(SettingsNavigation.self)
    private var navigation: SettingsNavigation?

    func body(content: Content) -> some View {
        content
            .anchoring(presence.anchor)
            .onAppear {
                guard let page else {
                    presence.isPresented = isPresented
                    return
                }
                guard let navigation else {
                    preconditionFailure(
                        "A Settings pane needs its window's SettingsNavigation"
                    )
                }
                presence.isPresented = { [isPresented] in
                    navigation.selectedPage == page && isPresented()
                }
            }
    }
}
