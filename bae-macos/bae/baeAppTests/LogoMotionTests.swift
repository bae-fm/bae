import AppKit
@_spi(Testing) import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The logo's sheep and word move on a native view's display link: the view
/// lifts and turns the piece SwiftUI drew once, the way SwiftUI's own offset
/// and rotation did.
@MainActor
struct LogoMotionTests {
    @Test(
        "A positive tilt turns a piece clockwise on the screen, as SwiftUI's does"
    )
    func tiltTurnsClockwise() async throws {
        try await withMovingLogo { pieces in
            for piece in pieces {
                // At 3.65 s the tilt is at its far end, 2 degrees clockwise.
                piece.step(at: 7.3 / 2)
                let rotor = piece.rotor
                let left = rotor.convert(
                    NSPoint(x: rotor.bounds.minX, y: rotor.bounds.midY),
                    to: nil
                )
                let right = rotor.convert(
                    NSPoint(x: rotor.bounds.maxX, y: rotor.bounds.midY),
                    to: nil
                )
                // The window's y runs up: clockwise lowers the right edge.
                #expect(right.y < left.y)
            }
        }
    }

    @Test(
        "A lift moves a piece up the screen and none moves it below its place"
    )
    func liftMovesUp() async throws {
        try await withMovingLogo { pieces in
            for piece in pieces {
                piece.step(at: 6.0)
                let middle = NSPoint(
                    x: piece.rotor.bounds.midX,
                    y: piece.rotor.bounds.midY
                )
                let rest = piece.rotor.convert(middle, to: nil)
                piece.step(at: 6.0 * 1.5)
                let lifted = piece.rotor.convert(middle, to: nil)
                #expect(lifted.y > rest.y)
            }
        }
    }

    private func withMovingLogo(
        _ body: ([BobbingView]) async throws -> Void
    ) async throws {
        let size = NSSize(width: 280, height: 220)
        let view = Logo(size: 120, bob: true, glow: true)
            .frame(width: size.width, height: size.height)
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            _,
            host in
            try await SnapshotTestSupport.settle(host)
            let pieces = Self.pieces(in: host)
            #expect(pieces.count == 2, "the sheep and the word move")
            try await body(pieces)
        }
    }

    private static func pieces(in view: NSView) -> [BobbingView] {
        view.subviews.flatMap { sub in
            (sub as? BobbingView).map { [$0] } ?? pieces(in: sub)
        }
    }
}
