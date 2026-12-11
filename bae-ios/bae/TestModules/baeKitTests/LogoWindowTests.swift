@_spi(Testing) import BaeKitViews
import SwiftUI
import XCTest

final class LogoWindowTests: XCTestCase {
    private let floating: Set = [LogoMotion.riseKey, LogoMotion.tiltKey]

    @MainActor
    func testAPieceFloatsAgainWhenItComesBackToAWindow() throws {
        let (window, piece) = pieceInAWindow()
        let layer = try XCTUnwrap(piece.subviews.first).layer
        XCTAssertEqual(Set(layer.animationKeys() ?? []), floating)

        piece.removeFromSuperview()
        XCTAssertEqual(layer.animationKeys() ?? [], [])

        window.addSubview(piece)
        XCTAssertEqual(Set(layer.animationKeys() ?? []), floating)
    }

    /// As the app goes to the background, iOS removes every animation that is
    /// removed on completion, and nothing adds the float again. A test cannot
    /// take its process there, and posting the app's notifications removes no
    /// animation.
    @MainActor
    func testTheFloatIsKeptThroughTheBackground() throws {
        let (window, piece) = pieceInAWindow()
        let layer = try XCTUnwrap(piece.subviews.first).layer
        try withExtendedLifetime(window) {
            for key in floating {
                let animation = try XCTUnwrap(layer.animation(forKey: key), key)
                XCTAssertFalse(animation.isRemovedOnCompletion, key)
            }
        }
    }

    /// A floating piece and the window it is in. The layer that floats is its
    /// first subview's.
    @MainActor
    private func pieceInAWindow() -> (UIWindow, BobbingView) {
        let window = UIWindow(frame: CGRect(x: 0, y: 0, width: 200, height: 200))
        let piece = BobbingView(content: Color.red, rise: 10, delay: 0)
        piece.frame = CGRect(x: 50, y: 50, width: 100, height: 100)
        window.addSubview(piece)
        return (window, piece)
    }
}
