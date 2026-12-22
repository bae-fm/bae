import AppKit
import SwiftUI

/// Whether a pane or a sheet is on screen, which a write it started reads as
/// it fails: the pane or sheet shows the failure while it is on screen, and
/// the app's alert shows it once it has closed, as its own state then shows
/// nowhere.
@MainActor
final class ScreenPresence {
    fileprivate weak var view: NSView?

    var isOnScreen: Bool { view?.window?.isVisible == true }
}

extension View {
    /// Records in `presence` where this view is.
    func tracksPresence(_ presence: ScreenPresence) -> some View {
        background {
            PresenceProbe(presence: presence).allowsHitTesting(false)
        }
    }
}

/// An empty view behind the pane, whose window tells whether the pane shows.
private struct PresenceProbe: NSViewRepresentable {
    let presence: ScreenPresence

    func makeNSView(context _: Context) -> NSView {
        let view = NSView()
        presence.view = view
        return view
    }

    func updateNSView(_ view: NSView, context _: Context) {
        presence.view = view
    }
}
