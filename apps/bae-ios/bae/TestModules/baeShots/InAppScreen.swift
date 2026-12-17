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
    static func enableAccessibility(clock: ContinuousClock, before end: ContinuousClock.Instant)
        async throws
    {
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
        // On a fresh simulator UIKit loads its accessibility support on a
        // later run loop turn, after the two setters return.
        let selector = NSSelectorFromString(automationTypeName)
        while !NSObject().responds(to: selector) {
            guard clock.now < end else {
                throw Missing(description: "UIKit did not load \(automationTypeName) on NSObject.")
            }
            await DisplayFrames.wait()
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
        var previous: Sample?
        var captures = 0
        while true {
            await displayed()
            let next = try Sample(frame, in: capture(), scale: display.scale)
            captures += 1
            if let previous, next.matches(previous) {
                let image = UIImage(cgImage: next.image, scale: display.scale, orientation: .up)
                return (image, captures)
            }
            guard clock.now < end else {
                throw Missing(description: "The scene kept changing.")
            }
            previous = next
        }
    }

    /// Cropping can leave the display's backing buffer attached to the image.
    /// Read the visible bytes of each row from the original display at its
    /// native precision, excluding neighbouring pixels and row padding.
    struct Sample {
        let image: CGImage
        private let pixels: Data
        private let first: Int
        private let width: Int
        private let stride: Int
        private let mask: [UInt8]?

        @MainActor
        init(_ frame: CGRect, in screen: UIImage, scale: CGFloat) throws {
            guard screen.scale == scale, screen.imageOrientation == .up,
                CGRect(origin: .zero, size: screen.size).contains(frame),
                let source = screen.cgImage,
                let cut = ShotRunner.crop(screen, to: frame, scale: scale)
            else {
                throw Missing(
                    description: "The simulator did not capture the scene's frame at display scale."
                )
            }
            // ShotRunner.crop rounds the edges outwards to integral pixels.
            let x = Int((frame.minX * scale).rounded(.down))
            let y = Int((frame.minY * scale).rounded(.down))
            let bytes = source.bitsPerPixel / 8
            let stride = source.bytesPerRow
            guard bytes > 0, source.bitsPerPixel.isMultiple(of: 8),
                x >= 0, x + cut.width <= source.width, y >= 0, y + cut.height <= source.height,
                stride >= source.width * bytes, let raw = source.dataProvider?.data,
                CFDataGetLength(raw) >= (y + cut.height - 1) * stride + (x + cut.width) * bytes
            else {
                throw Missing(description: "The simulator returned no readable rows for the scene.")
            }
            image = cut
            pixels = raw as Data
            first = y * stride + x * bytes
            width = cut.width * bytes
            self.stride = stride
            mask = try Self.colorMask(source)
        }

        /// One pixel in memory order. Core Graphics names the skipped bits in
        /// logical order, before it reverses the bytes of a little-endian word.
        private static func colorMask(_ source: CGImage) throws -> [UInt8]? {
            let alpha = source.alphaInfo
            guard alpha == .noneSkipFirst || alpha == .noneSkipLast else { return nil }
            let bytes = source.bitsPerPixel / 8
            let word: Int
            switch source.bitmapInfo.byteOrder {
            case .order16Little: word = 2
            case .order32Little: word = 4
            case .orderDefault, .order16Big, .order32Big: word = 1
            default:
                throw Missing(description: "The simulator used an unknown byte order.")
            }
            guard let space = source.colorSpace, bytes.isMultiple(of: word) else {
                throw Missing(description: "The simulator returned an invalid pixel layout.")
            }
            let colorBits = space.numberOfComponents * source.bitsPerComponent
            guard colorBits > 0, colorBits <= source.bitsPerPixel else {
                throw Missing(description: "The simulator returned an invalid color depth.")
            }
            let start = alpha == .noneSkipFirst ? source.bitsPerPixel - colorBits : 0
            var mask = [UInt8](repeating: 0, count: bytes)
            for bit in start..<(start + colorBits) {
                let byte = bit / 8
                let index = byte / word * word + (word - 1 - byte % word)
                mask[index] |= 0x80 >> (bit % 8)
            }
            return mask
        }

        private func row(_ index: Int) -> Data {
            let start = first + index * stride
            return pixels[start..<(start + width)]
        }

        func matches(_ other: Sample) -> Bool {
            guard image.width == other.image.width, image.height == other.image.height,
                image.bitsPerPixel == other.image.bitsPerPixel,
                image.bitsPerComponent == other.image.bitsPerComponent,
                image.bitmapInfo == other.image.bitmapInfo,
                image.colorSpace == other.image.colorSpace
            else { return false }
            for index in 0..<image.height {
                let lhs = row(index)
                let rhs = other.row(index)
                if lhs == rhs { continue }
                guard let mask else { return false }
                let same = lhs.withUnsafeBytes { (left: UnsafeRawBufferPointer) in
                    rhs.withUnsafeBytes { (right: UnsafeRawBufferPointer) in
                        for byte in 0..<width
                        where (left[byte] ^ right[byte]) & mask[byte % mask.count] != 0 {
                            return false
                        }
                        return true
                    }
                }
                if !same { return false }
            }
            return true
        }
    }

    /// Returns once the render server has had what the app drew for
    /// `frames` of the display's frames.
    static func displayed(frames: Int = 2) async {
        CATransaction.flush()
        await DisplayFrames.wait(frames)
    }
}
