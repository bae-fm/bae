import UIKit

@testable import IosApp

/// The virtual display that the iPhone app's window moves to when the hosted
/// tests run on a Mac, as bae-macos's hosted tests open their windows on
/// one, so the run's window never shows on the person's displays.
/// apps/bae-ios/test.sh's run adds the display, since the iPhone app's sandbox
/// keeps the app from adding one, and names it in BAE_HOSTED_TESTS_DISPLAY.
/// The iOS SDK declares no AppKit, so this reaches NSScreen and NSWindow
/// through the Objective-C runtime.
@MainActor
enum MacTestDisplay {
    /// Moves the app's window onto the run's display, once AppKit lists the
    /// display, waiting at most `seconds` for AppKit.
    static func showTheAppsWindow(within seconds: Double) throws {
        guard
            let named = ProcessInfo.processInfo.environment["BAE_HOSTED_TESTS_DISPLAY"],
            let id = UInt32(named)
        else {
            throw MacTestDisplayError(
                "BAE_HOSTED_TESTS_DISPLAY names none: run the tests with apps/bae-ios/test.sh"
            )
        }
        let screen = try screen(listed: id, within: seconds)
        let area = (MacAppKit.value("frame", of: screen) as NSValue).cgRectValue
        let windows: [NSObject] = MacAppKit.value("windows", of: MacAppKit.application)
        let shown = windows.filter { window in MacAppKit.value("isVisible", of: window) }
        guard !shown.isEmpty else {
            throw MacTestDisplayError("the app shows no window to move onto display \(id)")
        }
        for window in shown {
            let frame = (MacAppKit.value("frame", of: window) as NSValue).cgRectValue
            place(
                window,
                at: CGRect(
                    x: area.minX,
                    y: area.maxY - frame.height,
                    width: frame.width,
                    height: frame.height
                )
            )
            guard let on = window.value(forKey: "screen") as? NSObject, on === screen else {
                throw MacTestDisplayError("AppKit left the app's window off display \(id)")
            }
        }
    }

    /// NSWindow's `setFrame:display:`.
    private static func place(_ window: NSObject, at frame: CGRect) {
        typealias SetFrame = @convention(c) (AnyObject, Selector, CGRect, ObjCBool) -> Void
        let selector = NSSelectorFromString("setFrame:display:")
        unsafeBitCast(window.method(for: selector), to: SetFrame.self)(
            window,
            selector,
            frame,
            true
        )
    }

    /// The NSScreen of display `id`, once AppKit lists it, which it tells by
    /// posting NSApplicationDidChangeScreenParametersNotification.
    private static func screen(listed id: UInt32, within seconds: Double) throws -> NSObject {
        let deadline = Date(timeIntervalSinceNow: seconds)
        // An observer, whose notification wakes the run loop.
        let changes = NotificationCenter.default.addObserver(
            forName: Notification.Name("NSApplicationDidChangeScreenParametersNotification"),
            object: nil,
            queue: nil
        ) { _ in }
        defer { NotificationCenter.default.removeObserver(changes) }
        while true {
            if let screen = screen(of: id) { return screen }
            guard Date() < deadline else {
                throw MacTestDisplayError("AppKit never listed display \(id) in \(Int(seconds)) s")
            }
            RunLoop.current.run(mode: .default, before: deadline)
        }
    }

    /// The NSScreen of display `id`, if AppKit lists one.
    private static func screen(of id: UInt32) -> NSObject? {
        guard let type = NSClassFromString("NSScreen"),
            let screens = (type as AnyObject).value(forKey: "screens") as? [NSObject]
        else {
            preconditionFailure("AppKit lists its screens")
        }
        return screens.first { screen in
            let description: [String: Any] = MacAppKit.value("deviceDescription", of: screen)
            guard let number = description["NSScreenNumber"] as? NSNumber else {
                preconditionFailure("AppKit gives each screen its display's number")
            }
            return number.uint32Value == id
        }
    }
}

/// The hosted tests found no virtual display to move the app's window to.
struct MacTestDisplayError: Error, CustomStringConvertible {
    let reason: String

    init(_ reason: String) {
        self.reason = reason
    }

    var description: String { "The hosted tests need a virtual display. \(reason)" }
}
