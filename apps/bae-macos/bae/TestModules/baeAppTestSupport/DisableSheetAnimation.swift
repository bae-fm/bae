import AppKit
import SwiftUI

/// Turns off AppKit's sheet animation as SwiftUI puts the content in its window.
public struct DisableSheetAnimation: NSViewRepresentable {
    public init() {}

    public func makeNSView(context: Context) -> NSView { WindowAnchor() }

    public func updateNSView(_: NSView, context: Context) {}

    private final class WindowAnchor: NSView {
        override func viewWillMove(toWindow newWindow: NSWindow?) {
            super.viewWillMove(toWindow: newWindow)
            guard let newWindow else { return }
            precondition(
                !newWindow.isVisible || newWindow.animationBehavior == .none,
                "The sheet appeared before the shot disabled its animation."
            )
            newWindow.animationBehavior = .none
        }
    }
}
