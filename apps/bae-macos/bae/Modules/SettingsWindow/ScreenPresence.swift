import AppKit
import BaeKitViews
import SwiftUI

/// Whether a pane or a sheet is on screen, which a write it started reads as
/// it fails: the pane or sheet shows the failure while it is on screen, and
/// the app's alert shows it once it has closed, as its own state then shows
/// nowhere.
@MainActor
final class ScreenPresence {
    fileprivate let anchor = WindowAnchor()

    var isOnScreen: Bool { anchor.window?.isVisible == true }
}

extension View {
    /// Records in `presence` where this view is.
    func tracksPresence(_ presence: ScreenPresence) -> some View {
        anchoring(presence.anchor)
    }
}
