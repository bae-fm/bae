import AppKit
@_spi(Testing) import BaeKit
import SwiftUI
import Testing

@testable import bae

/// The logo's sheep and word move on a native view's display link, which lifts
/// and turns the piece SwiftUI drew once: a positive tilt turns it clockwise on
/// the screen and a lift moves it up. The tests run the frames themselves, in
/// a window past every display, and never wait for the link.
@MainActor
struct LogoMotionTests {
    /// A piece of the logo and the seconds it floats behind the sheep.
    enum Piece: CaseIterable, CustomTestStringConvertible {
        case sheep
        case word

        var delay: Double { self == .sheep ? 0 : 2 }
        var testDescription: String {
            self == .sheep ? "the sheep" : "the word"
        }
    }

    @Test(
        "A positive tilt turns a piece clockwise on the screen",
        arguments: Piece.allCases
    )
    func tiltTurnsClockwise(_ piece: Piece) async throws {
        try await withMoving(piece) { view in
            // Half a tilt period after rest the tilt is at its far end, 2
            // degrees clockwise.
            view.step(at: piece.delay + 7.3 / 2)
            let rotor = view.rotor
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

    @Test(
        "A lift moves a piece up the screen",
        arguments: Piece.allCases
    )
    func liftMovesUp(_ piece: Piece) async throws {
        try await withMoving(piece) { view in
            let middle = NSPoint(
                x: view.rotor.bounds.midX,
                y: view.rotor.bounds.midY
            )
            view.step(at: piece.delay)
            let rest = view.rotor.convert(middle, to: nil)
            // Half a rise period after rest the piece is at its highest.
            view.step(at: piece.delay + 3)
            let lifted = view.rotor.convert(middle, to: nil)
            #expect(lifted.y > rest.y)
        }
    }

    private func withMoving(
        _ piece: Piece,
        _ body: (BobbingView) -> Void
    ) async throws {
        let size = NSSize(width: 280, height: 220)
        let view = Logo(size: 120, bob: true, glow: true)
            .frame(width: size.width, height: size.height)
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            _,
            host in
            host.layoutSubtreeIfNeeded()
            let pieces = Self.pieces(in: host)
            #expect(pieces.count == 2, "the sheep and the word move")
            body(pieces[piece == .sheep ? 0 : 1])
        }
    }

    private static func pieces(in view: NSView) -> [BobbingView] {
        view.subviews.flatMap { sub in
            (sub as? BobbingView).map { [$0] } ?? pieces(in: sub)
        }
    }
}
