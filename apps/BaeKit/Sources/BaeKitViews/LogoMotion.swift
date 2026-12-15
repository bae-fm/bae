import BaeKit
import QuartzCore
import SwiftUI

/// How the logo's sheep and word float and tilt: two repeating Core Animation
/// animations on a piece's layer, which the render server plays, so the app
/// runs nothing for each frame.
@_spi(Testing)
public enum LogoMotion {
    /// The key of the animation that lifts a piece.
    public static let riseKey = "logoRise"
    /// The key of the animation that tilts a piece.
    public static let tiltKey = "logoTilt"
    private static let risePeriod = 6.0
    private static let tiltPeriod = 7.3
    private static let tiltDegrees = 2.0

    /// Floats `layer`, whose size is `size`, in a superlayer whose y runs
    /// down: it rises by up to `rise` points and back, and tilts about its
    /// middle, `delay` seconds behind the sheep. Each cycle is timed from the
    /// media clock's zero, so adding the animations again changes nothing on
    /// screen.
    static func float(
        _ layer: CALayer,
        size: CGSize,
        rise: CGFloat,
        delay: Double
    ) {
        let lift = swing(
            "position.y",
            period: risePeriod,
            delay: delay,
            on: layer
        )
        // Added to wherever layout puts the layer.
        lift.isAdditive = true
        lift.fromValue = 0
        lift.toValue = -rise
        layer.add(lift, forKey: riseKey)

        let tilt = swing(
            "transform",
            period: tiltPeriod,
            delay: delay,
            on: layer
        )
        // From the layer's anchor point, which AppKit puts at a corner, to
        // its middle.
        let x = size.width * (0.5 - layer.anchorPoint.x)
        let y = size.height * (0.5 - layer.anchorPoint.y)
        func turned(_ degrees: Double) -> CATransform3D {
            var transform = CATransform3DMakeTranslation(x, y, 0)
            transform = CATransform3DRotate(
                transform,
                degrees * .pi / 180,
                0,
                0,
                1
            )
            return CATransform3DTranslate(transform, -x, -y, 0)
        }
        // With y running down, a positive angle turns clockwise on the screen.
        tilt.fromValue = turned(-tiltDegrees)
        tilt.toValue = turned(tiltDegrees)
        layer.add(tilt, forKey: tiltKey)
    }

    static func rest(_ layer: CALayer) {
        layer.removeAnimation(forKey: riseKey)
        layer.removeAnimation(forKey: tiltKey)
    }

    /// An endless swing there and back once every `period` seconds, eased as
    /// a cosine.
    private static func swing(
        _ keyPath: String,
        period: Double,
        delay: Double,
        on layer: CALayer
    ) -> CABasicAnimation {
        let animation = CABasicAnimation(keyPath: keyPath)
        animation.duration = period / 2
        animation.autoreverses = true
        animation.repeatCount = .infinity
        // The cubic curve closest to half a cosine.
        animation.timingFunction = CAMediaTimingFunction(
            controlPoints: 0.3642,
            0,
            0.6358,
            1
        )
        let now = CACurrentMediaTime()
        let cycleStart =
            now - (now - delay).truncatingRemainder(dividingBy: period)
        animation.beginTime = layer.convertTime(cycleStart, from: nil)
        // Otherwise iOS drops the animation when the app goes to the
        // background.
        animation.isRemovedOnCompletion = false
        return animation
    }
}

#if canImport(AppKit)
    import AppKit

    /// The logo piece's native view: the hosted drawing sits in a view whose
    /// layer floats.
    @_spi(Testing)
    public final class BobbingView: NSView {
        public override var isFlipped: Bool { true }

        /// The view whose layer floats.
        public let rotor = NSView()
        private let hosting: NSHostingView<AnyView>
        var rise: CGFloat {
            didSet { if rise != oldValue { needsLayout = true } }
        }
        var delay: Double {
            didSet { if delay != oldValue { needsLayout = true } }
        }

        init(content: some View, rise: CGFloat, delay: Double) {
            hosting = NSHostingView(rootView: AnyView(content))
            self.rise = rise
            self.delay = delay
            super.init(frame: .zero)
            hosting.sizingOptions = []
            hosting.safeAreaRegions = []
            rotor.wantsLayer = true
            rotor.addSubview(hosting)
            addSubview(rotor)
        }

        @available(*, unavailable)
        public required init?(coder: NSCoder) { nil }

        func take(_ content: some View) {
            hosting.rootView = AnyView(content)
        }

        func fit(_ proposal: ProposedViewSize) -> CGSize {
            proposal.replacingUnspecifiedDimensions(by: hosting.fittingSize)
        }

        public override func layout() {
            super.layout()
            rotor.frame = bounds
            hosting.frame = rotor.bounds
            float()
        }

        public override func setFrameSize(_ newSize: NSSize) {
            super.setFrameSize(newSize)
            needsLayout = true
        }

        public override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            needsLayout = true
            float()
        }

        /// Floats the piece while it is in a window.
        private func float() {
            guard let layer = rotor.layer else {
                preconditionFailure(
                    "AppKit gave the layer-backed logo piece no layer"
                )
            }
            if window == nil {
                LogoMotion.rest(layer)
            }
            else {
                LogoMotion.float(
                    layer,
                    size: bounds.size,
                    rise: rise,
                    delay: delay
                )
            }
        }
    }

    struct BobbingHost<Content: View>: NSViewRepresentable {
        let rise: CGFloat
        let delay: Double
        let content: Content

        func makeNSView(context: Context) -> BobbingView {
            BobbingView(content: content, rise: rise, delay: delay)
        }

        func updateNSView(_ view: BobbingView, context: Context) {
            view.rise = rise
            view.delay = delay
            view.take(content)
        }

        func sizeThatFits(
            _ proposal: ProposedViewSize,
            nsView view: BobbingView,
            context: Context
        ) -> CGSize? {
            view.fit(proposal)
        }
    }
#else
    import UIKit

    /// The logo piece's native view: the layer of the hosted drawing's view
    /// floats.
    @_spi(Testing)
    public final class BobbingView: UIView {
        private let hosting: UIHostingController<AnyView>
        var rise: CGFloat {
            didSet { if rise != oldValue { setNeedsLayout() } }
        }
        var delay: Double {
            didSet { if delay != oldValue { setNeedsLayout() } }
        }

        public init(content: some View, rise: CGFloat, delay: Double) {
            hosting = UIHostingController(rootView: AnyView(content))
            self.rise = rise
            self.delay = delay
            super.init(frame: .zero)
            hosting.sizingOptions = []
            hosting.view.backgroundColor = .clear
            addSubview(hosting.view)
        }

        @available(*, unavailable)
        public required init?(coder: NSCoder) { nil }

        func take(_ content: some View) {
            hosting.rootView = AnyView(content)
        }

        func fit(_ proposal: ProposedViewSize) -> CGSize {
            hosting.sizeThatFits(
                in: CGSize(
                    width: proposal.width ?? .infinity,
                    height: proposal.height ?? .infinity
                )
            )
        }

        public override func layoutSubviews() {
            super.layoutSubviews()
            hosting.view.frame = bounds
            float()
        }

        public override func didMoveToWindow() {
            super.didMoveToWindow()
            setNeedsLayout()
            float()
        }

        /// Floats the piece while it is in a window.
        private func float() {
            if window == nil {
                LogoMotion.rest(hosting.view.layer)
            }
            else {
                LogoMotion.float(
                    hosting.view.layer,
                    size: bounds.size,
                    rise: rise,
                    delay: delay
                )
            }
        }
    }

    struct BobbingHost<Content: View>: UIViewRepresentable {
        let rise: CGFloat
        let delay: Double
        let content: Content

        func makeUIView(context: Context) -> BobbingView {
            BobbingView(content: content, rise: rise, delay: delay)
        }

        func updateUIView(_ view: BobbingView, context: Context) {
            view.rise = rise
            view.delay = delay
            view.take(content)
        }

        func sizeThatFits(
            _ proposal: ProposedViewSize,
            uiView view: BobbingView,
            context: Context
        ) -> CGSize? {
            view.fit(proposal)
        }
    }
#endif
