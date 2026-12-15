import UIKit

/// What the shots test asks of the simulator's system from inside the app's
/// own process, which only Apple's private functions give. Each private
/// function is behind one wrapper here, so that an Xcode that changes or
/// removes one fails in that wrapper, with the function's name.
@MainActor
enum InAppScreen {
    struct Missing: Error, CustomStringConvertible {
        let description: String
    }

    /// Turns the accessibility runtime on, as a UI test's driver does, so
    /// that SwiftUI and UIKit build the accessibility tree that the shots
    /// list. It calls the private `_AXSSetAutomationEnabled` and
    /// `_AXSApplicationAccessibilitySetEnabled` of libAccessibility, which
    /// set the system's two switches for it.
    static func enableAccessibility() throws {
        guard let library = dlopen("/usr/lib/libAccessibility.dylib", RTLD_NOW) else {
            throw Missing(description: "libAccessibility.dylib did not load")
        }
        guard NSObject().responds(to: NSSelectorFromString(automationTypeName)) else {
            throw Missing(description: "NSObject has no \(automationTypeName) any more")
        }
        for name in ["_AXSApplicationAccessibilitySetEnabled", "_AXSSetAutomationEnabled"] {
            guard let symbol = dlsym(library, name) else {
                throw Missing(description: "libAccessibility has no \(name) any more")
            }
            typealias Set = @convention(c) (Bool) -> Void
            unsafeBitCast(symbol, to: Set.self)(true)
        }
    }

    /// The kind of element XCUITest lists `object` as, which VoiceOver's
    /// traits do not tell for a sheet, an alert or a popover: the number of
    /// UIKit's private `_accessibilityAutomationType`, which the object
    /// answers. The numbers differ from `XCUIElement.ElementType`'s raw values
    /// for these kinds only, so each one used is named in `InAppTree`.
    static func automationType(of object: NSObject) throws -> Int {
        guard let type = object.value(forKey: automationTypeName) as? Int else {
            throw Missing(description: "\(automationTypeName) no longer answers an Int")
        }
        return type
    }

    private static let automationTypeName = "_accessibilityAutomationType"

    /// What the screen shows, every window of every process composited: the
    /// app's, the keyboard's and the status bar. It calls UIKit's private
    /// `_UICreateScreenUIImage`, which returns the render server's picture
    /// of the whole screen as a retained image.
    static func capture() throws -> UIImage {
        let every = UnsafeMutableRawPointer(bitPattern: -2)
        guard let symbol = dlsym(every, "_UICreateScreenUIImage") else {
            throw Missing(description: "UIKit has no _UICreateScreenUIImage any more")
        }
        typealias Create = @convention(c) () -> Unmanaged<UIImage>
        return unsafeBitCast(symbol, to: Create.self)().takeRetainedValue()
    }

    /// Whether two captures of the screen draw the same pixels.
    static func drawSame(_ first: UIImage, _ second: UIImage) throws -> Bool {
        guard let one = first.cgImage?.dataProvider?.data,
            let two = second.cgImage?.dataProvider?.data
        else { throw Missing(description: "a capture of the screen has no pixel data") }
        return CFEqual(one, two)
    }

    /// Returns once the render server has had what the app drew for
    /// `frames` of the display's frames.
    static func displayed(frames: Int = 2) async {
        CATransaction.flush()
        let ticks = Ticks(frames)
        await withCheckedContinuation { continuation in
            ticks.start(continuation)
        }
    }

    private final class Ticks: NSObject {
        private var left: Int
        private var link: CADisplayLink?
        private var continuation: CheckedContinuation<Void, Never>?

        init(_ frames: Int) {
            left = frames
        }

        @MainActor
        func start(_ continuation: CheckedContinuation<Void, Never>) {
            self.continuation = continuation
            let link = CADisplayLink(target: self, selector: #selector(tick))
            self.link = link
            link.add(to: .main, forMode: .common)
        }

        @objc
        private func tick() {
            left -= 1
            guard left <= 0 else { return }
            link?.invalidate()
            continuation?.resume()
            continuation = nil
        }
    }
}
