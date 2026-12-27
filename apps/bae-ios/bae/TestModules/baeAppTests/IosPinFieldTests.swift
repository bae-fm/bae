import IosComponents
import SwiftUI
import XCTest

@testable import baeAppTestSupport

final class IosPinFieldTests: HostedTestCase {
    @MainActor
    func testThePinFieldShowsOnlyAsciiDigits() async throws {
        let screen = try await HostedScreen.viewOnFakeHost(PinEntry(), for: self)
        let pin = HostedQuery.field("PIN")
        let before = try await screen.settledBodies(of: "IosPinField")
        try await screen.type("０٤82", into: pin)
        let after = try await screen.settledBodies(of: "IosPinField")
        XCTAssertEqual(screen.find(pin)?.value, "82")
        XCTAssertLessThanOrEqual(after - before, 2)
    }

    /// A number reads from left to right in Arabic and Hebrew too, and the
    /// boxes as a group start at the right there, where the sheet's text does.
    @MainActor
    func testAPinReadsLeftToRightInARightToLeftLayout() async throws {
        let rightToLeft = try await drawn("1234", .rightToLeft)
        let inOrder = try await drawn("1234", .leftToRight)
        let reversed = try await drawn("4321", .leftToRight)

        XCTAssertEqual(rightToLeft.fromRight, inOrder.fromLeft, accuracy: 0.5)
        XCTAssertGreaterThan(rightToLeft.fromLeft, inOrder.fromLeft)
        XCTAssertLessThan(
            difference(rightToLeft.pixels, inOrder.pixels),
            difference(rightToLeft.pixels, reversed.pixels)
        )
    }

    /// The boxes of a PIN field as the window draws them.
    private struct DrawnBoxes {
        /// How far they are from the window's left edge.
        let fromLeft: CGFloat
        /// How far they are from the window's right edge.
        let fromRight: CGFloat
        /// How bright each of their pixels is.
        let pixels: [UInt8]
    }

    /// The boxes of a field with `code` in it, once it has settled.
    @MainActor
    private func drawn(_ code: String, _ direction: LayoutDirection) async throws -> DrawnBoxes {
        let screen = try await HostedScreen.viewOnFakeHost(
            ShownPin(code: code).environment(\.layoutDirection, direction),
            for: self
        )
        try await screen.untilSettled("the PIN field to draw")
        let window = screen.window
        // The text field is behind the boxes, in the same place.
        let boxes = try XCTUnwrap(screen.find(.field("PIN"))).frame
        let image = UIGraphicsImageRenderer(bounds: boxes)
            .image { _ in
                window.drawHierarchy(in: window.bounds, afterScreenUpdates: true)
            }
        return DrawnBoxes(
            fromLeft: boxes.minX - window.bounds.minX,
            fromRight: window.bounds.maxX - boxes.maxX,
            pixels: try brightness(of: XCTUnwrap(image.cgImage))
        )
    }

    private func brightness(of image: CGImage) throws -> [UInt8] {
        var pixels = [UInt8](repeating: 0, count: image.width * image.height)
        try pixels.withUnsafeMutableBytes { bytes in
            let context = try XCTUnwrap(
                CGContext(
                    data: bytes.baseAddress,
                    width: image.width,
                    height: image.height,
                    bitsPerComponent: 8,
                    bytesPerRow: image.width,
                    space: CGColorSpaceCreateDeviceGray(),
                    bitmapInfo: CGImageAlphaInfo.none.rawValue
                )
            )
            context.draw(image, in: CGRect(x: 0, y: 0, width: image.width, height: image.height))
        }
        return pixels
    }

    /// How much two pictures of one size differ, over their pixels. The system
    /// dithers what a window draws for the display it is on, so no two
    /// pictures need to be equal.
    private func difference(_ one: [UInt8], _ other: [UInt8]) -> Int {
        XCTAssertEqual(one.count, other.count)
        return zip(one, other).reduce(0) { $0 + abs(Int($1.0) - Int($1.1)) }
    }
}

/// A PIN field with every digit typed and no focus, so no caret blinks in its
/// picture.
private struct ShownPin: View {
    let code: String
    @FocusState
    private var focused: Bool

    var body: some View {
        IosPinField(code: .constant(code), digits: 4, label: Text("PIN"), focus: $focused)
    }
}

private struct PinEntry: View {
    @State
    private var code = ""
    @FocusState
    private var focused: Bool

    var body: some View {
        IosPinField(code: $code, digits: 4, label: Text("PIN"), focus: $focused)
            .onAppear { focused = true }
    }
}
