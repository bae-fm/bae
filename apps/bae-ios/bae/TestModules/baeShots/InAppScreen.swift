import UIKit

@testable import ShotsRunner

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
        for name in ["_AXSApplicationAccessibilitySetEnabled", "_AXSSetAutomationEnabled"] {
            guard let symbol = dlsym(library, name) else {
                throw Missing(description: "libAccessibility has no \(name) any more")
            }
            typealias Set = @convention(c) (Bool) -> Void
            unsafeBitCast(symbol, to: Set.self)(true)
        }
        // The accessibility runtime adds this method to NSObject only once it
        // is on, so the check follows the two calls above.
        guard NSObject().responds(to: NSSelectorFromString(automationTypeName)) else {
            throw Missing(description: "NSObject has no \(automationTypeName) any more")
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
    private static func capture() throws -> UIImage {
        let every = UnsafeMutableRawPointer(bitPattern: -2)
        guard let symbol = dlsym(every, "_UICreateScreenUIImage") else {
            throw Missing(description: "UIKit has no _UICreateScreenUIImage any more")
        }
        typealias Create = @convention(c) () -> Unmanaged<UIImage>
        return unsafeBitCast(symbol, to: Create.self)().takeRetainedValue()
    }

    /// The system draws menus and keyboards outside the app. Wait for
    /// successive samples of the scene's pixels to agree.
    static func settledPicture(
        of frame: CGRect,
        on display: UIScreen,
        clock: ContinuousClock,
        before end: ContinuousClock.Instant
    ) async throws -> (image: UIImage, captures: Int) {
        var previous: Data?
        var captures = 0
        while true {
            await displayed()
            let next = try sample(frame, on: display)
            captures += 1
            if previous == next.pixels {
                let image = UIImage(cgImage: next.image, scale: display.scale, orientation: .up)
                return (image, captures)
            }
            guard clock.now < end else {
                throw Missing(description: "The scene kept changing.")
            }
            previous = next.pixels
        }
    }

    /// The exact crop to save and its pixels for the next display comparison.
    /// A cropped CGImage can keep the source buffer, including pixels beyond
    /// the scene. Use sRGB for comparison and encode the original crop.
    private static func sample(_ frame: CGRect, on display: UIScreen) throws -> (
        image: CGImage, pixels: Data
    ) {
        let screen = try capture()
        guard screen.scale == display.scale,
            CGRect(origin: .zero, size: screen.size).contains(frame),
            let cut = ShotRunner.crop(screen, to: frame, scale: screen.scale)
        else {
            throw Missing(
                description: "The simulator did not capture the scene's frame at display scale."
            )
        }
        if frame.size == screen.size {
            guard let pixels = cut.dataProvider?.data else {
                throw Missing(description: "The simulator returned no screen pixels.")
            }
            return (cut, pixels as Data)
        }
        let stride = cut.width * 4
        var pixels = Data(count: cut.height * stride)
        try pixels.withUnsafeMutableBytes { bytes in
            guard let space = CGColorSpace(name: CGColorSpace.sRGB),
                let context = CGContext(
                    data: bytes.baseAddress,
                    width: cut.width,
                    height: cut.height,
                    bitsPerComponent: 8,
                    bytesPerRow: stride,
                    space: space,
                    bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
                )
            else { throw Missing(description: "Core Graphics could not read the scene's pixels.") }
            context.draw(cut, in: CGRect(x: 0, y: 0, width: cut.width, height: cut.height))
        }
        return (cut, pixels)
    }

    /// Returns once the render server has had what the app drew for
    /// `frames` of the display's frames.
    static func displayed(frames: Int = 2) async {
        CATransaction.flush()
        await DisplayFrames.wait(frames)
    }
}
