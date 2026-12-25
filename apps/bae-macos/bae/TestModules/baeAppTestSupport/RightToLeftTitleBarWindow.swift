import AppKit
import SwiftUI

/// A window whose title bar runs from right to left, as on a Mac whose system
/// language is written from the right. AppKit puts its buttons at its right.
public final class RightToLeftTitleBarWindow: NSWindow {
    override public var windowTitlebarLayoutDirection:
        NSUserInterfaceLayoutDirection
    { .rightToLeft }
}

extension NSWindow {
    /// A 900 × 600 window, never ordered in, whose title bar runs as
    /// `titleBar` says.
    public static func offScreen(
        titleBar: LayoutDirection,
        styleMask: NSWindow.StyleMask
    ) -> NSWindow {
        let frame = CGRect(x: 0, y: 0, width: 900, height: 600)
        let window =
            titleBar == .rightToLeft
            ? RightToLeftTitleBarWindow(
                contentRect: frame,
                styleMask: styleMask,
                backing: .buffered,
                defer: false
            )
            : NSWindow(
                contentRect: frame,
                styleMask: styleMask,
                backing: .buffered,
                defer: false
            )
        window.isReleasedWhenClosed = false
        return window
    }
}
