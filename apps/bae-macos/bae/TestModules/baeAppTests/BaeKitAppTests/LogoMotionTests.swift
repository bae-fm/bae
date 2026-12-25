import AppKit
import BaeKit
import SwiftUI
import Testing

@_spi(Testing) @testable import BaeKitViews
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The logo's sheep and word float as two repeating Core Animation animations
/// on the layer of a native view, which holds the piece SwiftUI drew once: the
/// piece rises up the screen and tilts about its middle. The tests read the
/// animations in a hosted window and never wait for a frame.
@MainActor
struct LogoMotionTests {
    /// A piece of the logo at 120 points, with how far it rises.
    enum Piece: CaseIterable, CustomTestStringConvertible {
        case sheep
        case word

        /// 4% of the sheep's height, and 15% of the word's.
        var rise: CGFloat {
            self == .sheep ? 0.04 * 120 * 545 / 584 : 0.15 * 29
        }
        var testDescription: String {
            self == .sheep ? "the sheep" : "the word"
        }
    }

    /// One of the two animations, with the seconds of its cycle.
    enum Swing: CaseIterable, CustomTestStringConvertible {
        case rise
        case tilt

        var key: String {
            self == .rise ? LogoMotion.riseKey : LogoMotion.tiltKey
        }
        var period: Double { self == .rise ? 6 : 7.3 }
        var testDescription: String {
            self == .rise ? "the rise" : "the tilt"
        }
    }

    @Test("A piece rises and tilts for ever", arguments: Piece.allCases)
    func floatsForEver(_ piece: Piece) async throws {
        try await withPieces { pieces in
            let layer = try Self.layer(of: piece, in: pieces)
            let rise = try Self.animation(LogoMotion.riseKey, on: layer)
            let tilt = try Self.animation(LogoMotion.tiltKey, on: layer)
            for animation in [rise, tilt] {
                #expect(animation.repeatCount == .infinity)
                #expect(animation.autoreverses)
                #expect(!animation.isRemovedOnCompletion)
            }
            // Half of the 6 and the 7.3 second periods, each way.
            #expect(rise.duration == 3)
            #expect(tilt.duration == 3.65)
            let height = try #require(rise.toValue as? CGFloat)
            #expect(abs(abs(height) - piece.rise) < 0.001)
        }
    }

    @Test(
        "The word floats 2 seconds behind the sheep",
        arguments: Swing.allCases
    )
    func theWordIsBehind(_ swing: Swing) async throws {
        try await withPieces { pieces in
            let sheep = try Self.animation(
                swing.key,
                on: Self.layer(of: .sheep, in: pieces)
            )
            let word = try Self.animation(
                swing.key,
                on: Self.layer(of: .word, in: pieces)
            )
            let behind = word.beginTime - sheep.beginTime - 2
            #expect(abs(behind.remainder(dividingBy: swing.period)) < 0.001)
        }
    }

    @Test("A rise moves a piece up the screen", arguments: Piece.allCases)
    func riseMovesUp(_ piece: Piece) async throws {
        try await withPieces { pieces in
            let layer = try Self.layer(of: piece, in: pieces)
            let rise = try Self.animation(LogoMotion.riseKey, on: layer)
            let height = try #require(rise.toValue as? CGFloat)
            let root = try Self.root(above: layer)
            let rest = layer.convert(Self.middle(of: layer), to: root)
            // The model layer takes the animation's far end.
            layer.position.y += height
            let risen = layer.convert(Self.middle(of: layer), to: root)
            // The root layer's y runs up.
            #expect(risen.y > rest.y)
        }
    }

    @Test(
        "A tilt turns a piece clockwise about its middle",
        arguments: Piece.allCases
    )
    func tiltTurnsAboutTheMiddle(_ piece: Piece) async throws {
        try await withPieces { pieces in
            let layer = try Self.layer(of: piece, in: pieces)
            let tilt = try Self.animation(LogoMotion.tiltKey, on: layer)
            let clockwise = try #require(tilt.toValue as? CATransform3D)
            let root = try Self.root(above: layer)
            let middle = Self.middle(of: layer)
            let rest = layer.convert(middle, to: root)
            layer.transform = clockwise
            let turned = layer.convert(middle, to: root)
            #expect(abs(turned.x - rest.x) < 0.001)
            #expect(abs(turned.y - rest.y) < 0.001)
            let left = layer.convert(
                CGPoint(x: layer.bounds.minX, y: middle.y),
                to: root
            )
            let right = layer.convert(
                CGPoint(x: layer.bounds.maxX, y: middle.y),
                to: root
            )
            #expect(right.y < left.y)
        }
    }

    @Test(
        "A piece floats again when it comes back to a window",
        arguments: Piece.allCases
    )
    func floatsAgainInAWindow(_ piece: Piece) async throws {
        try await withPieces { pieces in
            let layer = try Self.layer(of: piece, in: pieces)
            let view = pieces[piece == .sheep ? 0 : 1]
            let parent = try #require(view.superview)
            view.removeFromSuperview()
            #expect(layer.animation(forKey: LogoMotion.riseKey) == nil)
            #expect(layer.animation(forKey: LogoMotion.tiltKey) == nil)
            parent.addSubview(view)
            _ = try Self.animation(LogoMotion.riseKey, on: layer)
            _ = try Self.animation(LogoMotion.tiltKey, on: layer)
        }
    }

    @Test("With Reduce Motion the logo holds still")
    func reduceMotionHoldsStill() async throws {
        try await withPieces(reduceMotion: true) { pieces in
            #expect(pieces.isEmpty)
        }
    }

    @Test("With a fixed clock the logo holds still")
    func aFixedClockHoldsStill() async throws {
        try await withPieces(
            clockNow: Date(timeIntervalSinceReferenceDate: 0)
        ) { pieces in
            #expect(pieces.isEmpty)
        }
    }

    @Test("A logo that does not float is at rest")
    func aLogoThatDoesNotFloatIsAtRest() async throws {
        try await withPieces(bob: false) { pieces in
            #expect(pieces.isEmpty)
        }
    }

    /// 0.52 of the sheep's 120 is 62.4, drawn 62, as the board and the
    /// Android app draw it.
    @Test("The word is a whole number of points wide")
    func theWordIsWholePointsWide() async throws {
        try await withPieces { pieces in
            try #require(pieces.count == 2, "the sheep and the word move")
            #expect(pieces[1].frame.width == 62)
        }
    }

    private func withPieces(
        bob: Bool = true,
        reduceMotion: Bool = false,
        clockNow: Date? = nil,
        _ body: ([BobbingView]) throws -> Void
    ) async throws {
        let size = NSSize(width: 280, height: 220)
        let view = Logo(size: 120, bob: bob, glow: true)
            .frame(width: size.width, height: size.height)
            .reducingMotion(reduceMotion)
            .environment(\.clockNow, clockNow)
        try await SnapshotTestSupport.withHostedWindow(view, size: size) {
            window,
            host in
            host.layoutSubtreeIfNeeded()
            // AppKit joins the views' layers into one tree as it displays.
            window.displayIfNeeded()
            try body(Self.pieces(in: host))
        }
    }

    private static func pieces(in view: NSView) -> [BobbingView] {
        view.subviews.flatMap { sub in
            (sub as? BobbingView).map { [$0] } ?? pieces(in: sub)
        }
    }

    private static func layer(
        of piece: Piece,
        in pieces: [BobbingView]
    ) throws -> CALayer {
        try #require(pieces.count == 2, "the sheep and the word move")
        return try #require(pieces[piece == .sheep ? 0 : 1].rotor.layer)
    }

    private static func animation(
        _ key: String,
        on layer: CALayer
    ) throws -> CABasicAnimation {
        try #require(layer.animation(forKey: key) as? CABasicAnimation)
    }

    private static func middle(of layer: CALayer) -> CGPoint {
        CGPoint(x: layer.bounds.midX, y: layer.bounds.midY)
    }

    private static func root(above layer: CALayer) throws -> CALayer {
        var root = try #require(layer.superlayer)
        while let above = root.superlayer {
            root = above
        }
        return root
    }
}
