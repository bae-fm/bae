import AppKit
import BaeKit
import SwiftUI

/// A ring that fills as far as one file's transfer has come: the stream hands
/// it each new share of the file, up to four a second, and the ring glides its
/// stroke there, so moving bytes run no SwiftUI update and nothing runs
/// between values. Before the stream names the file the ring is empty.
final class TransferRingNSView: NSView {
    /// The ring's width.
    static let lineWidth: CGFloat = 1.75

    private let track: CAShapeLayer = StillLayer.make()
    private let fill: CAShapeLayer = StillLayer.make()
    private lazy var following = ValueFollowing<Double> {
        [weak self] fraction, arrival in self?.show(fraction, arrival: arrival)
    }
    /// The share the ring shows; `nil` before the stream names the file.
    private var shown: Double?

    var color: NSColor {
        didSet { needsDisplay = true }
    }

    init(color: NSColor) {
        self.color = color
        super.init(frame: .zero)
        wantsLayer = true
        for ring in [track, fill] {
            ring.fillColor = nil
            ring.lineWidth = Self.lineWidth
            layer?.addSublayer(ring)
        }
        fill.lineCap = .round
        fill.strokeEnd = 0
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override var wantsUpdateLayer: Bool { true }

    override func updateLayer() {
        effectiveAppearance.performAsCurrentDrawingAppearance {
            track.strokeColor = NSColor(Theme.hairline).cgColor
            fill.strokeColor = color.cgColor
        }
    }

    override func layout() {
        super.layout()
        let inset = bounds.insetBy(dx: Self.lineWidth, dy: Self.lineWidth)
        // From the top, clockwise, as a ring fills.
        let path = CGMutablePath()
        let radius = min(inset.width, inset.height) / 2
        path.addArc(
            center: CGPoint(x: inset.midX, y: inset.midY),
            radius: radius,
            startAngle: .pi / 2,
            endAngle: .pi / 2 - 2 * .pi,
            clockwise: true
        )
        for ring in [track, fill] {
            ring.frame = bounds
            ring.path = path
        }
    }

    /// Show each share `source` hands the ring.
    func follow(_ source: LatestSource<Double>) {
        following.follow(source)
    }

    func stopFollowing() {
        following.stop()
    }

    private func show(_ fraction: Double?, arrival: FastValueArrival) {
        let share = min(max(fraction ?? 0, 0), 1)
        // A ring the file appears on, or leaves, shows its share at once.
        let glides = shown != nil && fraction != nil
        shown = fraction
        FastValueGlide.set(
            fill,
            "strokeEnd",
            to: CGFloat(share),
            arrival: glides ? arrival.toward(share: share) : .current
        )
    }
}
