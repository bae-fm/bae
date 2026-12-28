import AppKit
import BaeKit
import BaeKitStore
import QuartzCore
import Testing

@testable import MacComponents
@testable import StorageManager

/// A layer that presents the width a test gives it, as the render server's
/// copy does partway through a glide.
private final class PresentingLayer: CALayer {
    var presentedWidth: CGFloat?

    override func presentation() -> Self? {
        guard let presentedWidth else { return nil }
        let presented = Self()
        presented.bounds = CGRect(x: 0, y: 0, width: presentedWidth, height: 4)
        return presented
    }
}

/// The glides on `layer`: the animations whose key names a glide.
@MainActor
private func glides(on layer: CALayer?) -> [CABasicAnimation] {
    (layer?.animationKeys() ?? [])
        .filter { $0.hasPrefix("glide.") }
        .compactMap { layer?.animation(forKey: $0) as? CABasicAnimation }
}

@Suite("Fast value glides")
@MainActor
struct FastValueGlideTests {
    @Test(
        "a pushed value adds one linear quarter-second glide from what the layer presents"
    )
    func aPushedValueGlidesFromThePresentedValue() throws {
        let layer = PresentingLayer()
        layer.bounds = CGRect(x: 0, y: 0, width: 50, height: 4)
        layer.presentedWidth = 30

        FastValueGlide.set(layer, "bounds.size.width", to: 80, arrival: .pushed)

        let glide = try #require(glides(on: layer).only)
        #expect(glide.keyPath == "bounds.size.width")
        #expect((glide.fromValue as? NSNumber)?.doubleValue == 30)
        #expect((glide.toValue as? NSNumber)?.doubleValue == 80)
        #expect(glide.duration == 0.25)
        #expect(glide.timingFunction == CAMediaTimingFunction(name: .linear))
        #expect(layer.bounds.width == 80)
    }

    @Test(
        "a value during a glide replaces it with one glide from where it has got to"
    )
    func aValueDuringAGlideStartsFromThePresentedValue() throws {
        let layer = PresentingLayer()
        layer.bounds = CGRect(x: 0, y: 0, width: 20, height: 4)
        FastValueGlide.set(layer, "bounds.size.width", to: 60, arrival: .pushed)
        layer.presentedWidth = 45

        FastValueGlide.set(layer, "bounds.size.width", to: 90, arrival: .pushed)

        let glide = try #require(glides(on: layer).only)
        #expect((glide.fromValue as? NSNumber)?.doubleValue == 45)
        #expect((glide.toValue as? NSNumber)?.doubleValue == 90)
    }

    @Test("a current value shows at once and ends a glide")
    func aCurrentValueShowsAtOnce() {
        let layer = PresentingLayer()
        layer.bounds = CGRect(x: 0, y: 0, width: 20, height: 4)
        FastValueGlide.set(layer, "bounds.size.width", to: 60, arrival: .pushed)

        FastValueGlide.set(
            layer,
            "bounds.size.width",
            to: 70,
            arrival: .current
        )

        #expect(glides(on: layer).isEmpty)
        #expect(layer.bounds.width == 70)
    }

    @Test(
        "a bar glides to each pushed share, and shows its first share and done at once"
    )
    func aBarGlides() throws {
        let shares = LatestStream<Double>.written()
        let bar = ShareBarNSView(progress: 0, accent: .systemBlue)
        bar.frame = NSRect(x: 0, y: 0, width: 200, height: 4)
        bar.layoutSubtreeIfNeeded()
        bar.follow(shares.stream.source(for: "file"))
        let fill = try #require(bar.layer?.sublayers?.first?.sublayers?.last)

        shares.set(0.2, for: "file")
        #expect(glides(on: fill).isEmpty, "a fill that appears shows at once")
        #expect(fill.bounds.width == 40)

        shares.set(0.5, for: "file")
        let glide = try #require(glides(on: fill).only)
        #expect((glide.toValue as? NSNumber)?.doubleValue == 100)
        #expect(fill.bounds.width == 100)

        shares.set(1, for: "file")
        #expect(glides(on: fill).isEmpty, "done shows at once")
        #expect(fill.bounds.width == 200)
        bar.stopFollowing()
    }

    @Test("a ring glides its stroke to each pushed share")
    func aRingGlides() throws {
        let shares = LatestStream<Double>.written()
        let ring = ProgressRingNSView(color: .systemBlue)
        ring.frame = NSRect(x: 0, y: 0, width: 16, height: 16)
        ring.layoutSubtreeIfNeeded()
        ring.show(
            .followed(
                shares.stream.source(for: "file"),
                turnsWithoutShare: false
            )
        )
        let fill = try #require(
            ring.layer?.sublayers?.compactMap { $0 as? CAShapeLayer }.last
        )

        shares.set(0.25, for: "file")
        #expect(
            glides(on: fill).isEmpty,
            "a ring the file appears on shows at once"
        )
        #expect(fill.strokeEnd == 0.25)

        shares.set(0.75, for: "file")
        let glide = try #require(glides(on: fill).only)
        #expect(glide.keyPath == "strokeEnd")
        #expect((glide.toValue as? NSNumber)?.doubleValue == 0.75)
        #expect(fill.strokeEnd == 0.75)
        ring.stopFollowing()
    }

    @Test(
        "a held stretch that grows glides its end; one that appears or goes shows at once"
    )
    func heldStretchesGlideTheirGrowth() throws {
        let host = CALayer()
        let layers = ProgressTrackLayers()
        host.addSublayer(layers.track)
        layers.place(in: CGRect(x: 0, y: 0, width: 100, height: 4))
        let spanLayers = { layers.track.sublayers?.dropLast() ?? [] }

        layers.show(
            spans: [BridgeTrackSpan(start: 0, end: 0.4)],
            arrival: .pushed
        )
        #expect(spanLayers().flatMap { glides(on: $0) }.isEmpty)

        layers.show(
            spans: [BridgeTrackSpan(start: 0, end: 0.6)],
            arrival: .pushed
        )
        let grown = try #require(spanLayers().only)
        let glide = try #require(glides(on: grown).only)
        #expect((glide.toValue as? NSNumber)?.doubleValue == 60)

        layers.show(
            spans: [
                BridgeTrackSpan(start: 0, end: 0.6),
                BridgeTrackSpan(start: 0.75, end: 0.875),
            ],
            arrival: .pushed
        )
        let appeared = try #require(
            spanLayers().first { $0.frame.minX == 75 }
        )
        #expect(
            glides(on: appeared).isEmpty,
            "a stretch that appears shows at once"
        )
        #expect(appeared.frame.width == 12.5)
    }
}

extension Collection {
    /// The one element of a collection of one, else nil.
    fileprivate var only: Element? { count == 1 ? first : nil }
}
