import AppKit
import BaeKit
import BaeKitViews
import MacServices
import SwiftUI

/// Whether a pane or a sheet is still there, which a write it started reads as
/// it ends. While it is, the pane or sheet shows how the write ended. Once it
/// has closed, its own state shows nowhere, so the app's alert shows a
/// failure, and a success opens nothing.
@MainActor
public final class ScreenPresence {
    fileprivate let anchor = WindowAnchor()
    /// Whether the window is still on the pane's page and, for a sheet, what
    /// presents it still does. This holds until a view that tracks it says
    /// otherwise: a write starts only from a view that is up.
    fileprivate var presented: @MainActor () -> Bool = { true }

    public init() {}

    /// Whether the window is still on the pane's page and the sheet, if any,
    /// is still presented, whether or not the window shows: what a write that
    /// succeeded reads before it opens what follows it.
    public var isPresented: Bool { presented() }

    /// A way of closing that changes what is presented does so before the
    /// view leaves its window, and a window that closes changes only the
    /// window, so a screen is on screen while both hold.
    private var isOnScreen: Bool {
        presented() && anchor.window?.isVisible == true
    }

    /// Shows `failure` where the person looks: `here` shows it in the pane or
    /// sheet while that is on screen, and the app's alert shows it once it has
    /// started to close, as `alert` words it there, under `title`.
    public func show(
        _ failure: DisplayError,
        orAlertIn uiStore: UiStore,
        as alert: DisplayError? = nil,
        title: String? = nil,
        here: (DisplayError) -> Void
    ) {
        if isOnScreen {
            here(failure)
        }
        else {
            uiStore.showError(alert ?? failure, title: title)
        }
    }
}

extension EnvironmentValues {
    /// The page of the Settings pane a view is on, a sheet over the pane
    /// included when the pane's content presents it; nil outside a pane.
    @Entry
    public var settingsPage: SettingsPage?

    /// The sheet of the store that shows the view, none outside one.
    @Entry
    var presentedSheetId: UUID?
}

extension View {
    /// Records in `presence` where this view is and what presents it: the
    /// Settings pane it is on, and `isPresented`, which a sheet over the pane
    /// gives to read the state that presents it. A view outside a pane is
    /// presented as `isPresented` says.
    public func tracksPresence(
        _ presence: ScreenPresence,
        while isPresented: @escaping @MainActor () -> Bool = { true }
    ) -> some View {
        modifier(
            PresenceTracking(presence: presence, isPresented: isPresented)
        )
    }

    /// `tracksPresence(_:while:)` for a view that `uiStore` may show in one of
    /// its sheets: it is presented while the store keeps that sheet, or, in no
    /// sheet of the store, while it is in a window.
    public func tracksPresence(
        _ presence: ScreenPresence,
        inSheetOf uiStore: UiStore
    ) -> some View {
        modifier(SheetPresence(presence: presence, uiStore: uiStore))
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
                    presence.presented = isPresented
                    return
                }
                guard let navigation else {
                    preconditionFailure(
                        "A Settings pane needs its window's SettingsNavigation"
                    )
                }
                presence.presented = { [isPresented] in
                    navigation.selectedPage == page && isPresented()
                }
            }
    }
}

private struct SheetPresence: ViewModifier {
    let presence: ScreenPresence
    let uiStore: UiStore
    @Environment(\.presentedSheetId)
    private var sheetId

    func body(content: Content) -> some View {
        content.tracksPresence(presence) {
            [uiStore, sheetId, anchor = presence.anchor] in
            guard let sheetId else { return anchor.window != nil }
            return uiStore.sheets.contains { $0.id == sheetId }
        }
    }
}
