import QuartzCore
import SwiftUI

/// How the logo's sheep and word float and tilt: the pure function of time
/// that the native view on a display link applies to a layer.
enum LogoMotion {
    static let risePeriod = 6.0
    static let tiltPeriod = 7.3
    static let tiltDegrees = 2.0

    /// Where the piece is at `time` seconds: lifted by up to `rise` points
    /// and tilted, each from rest at time 0. A positive `tilt` turns the
    /// piece clockwise on the screen, as SwiftUI's `.degrees` do.
    struct Pose: Equatable {
        /// Points above its place; never negative.
        let lift: CGFloat
        /// Degrees, clockwise when positive.
        let tilt: Double
    }

    static func pose(at time: Double, rise: CGFloat) -> Pose {
        Pose(
            lift: rise * (1 - cos(phase(time, risePeriod))) / 2,
            tilt: -tiltDegrees * cos(phase(time, tiltPeriod))
        )
    }

    private static func phase(_ time: Double, _ period: Double) -> Double {
        2 * .pi * time / period
    }
}

#if canImport(AppKit)
    import AppKit

    /// The logo piece's native view: the hosted drawing sits in a view that
    /// the display link lifts and turns about its middle.
    @_spi(Testing)
    public final class BobbingView: NSView {
        public override var isFlipped: Bool { true }

        /// The view the display link lifts and turns.
        public let rotor = NSView()
        private let hosting: NSHostingView<AnyView>
        private var link: CADisplayLink?
        private lazy var ticker = FrameTicker { [weak self] time in
            self?.step(at: time)
        }
        var rise: CGFloat
        var delay: Double

        init(content: some View, rise: CGFloat, delay: Double) {
            hosting = NSHostingView(rootView: AnyView(content))
            self.rise = rise
            self.delay = delay
            super.init(frame: .zero)
            hosting.sizingOptions = []
            hosting.safeAreaRegions = []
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
            hosting.frame = rotor.bounds
            place(pose)
        }

        public override func setFrameSize(_ newSize: NSSize) {
            super.setFrameSize(newSize)
            rotor.frame = bounds
            hosting.frame = rotor.bounds
        }

        public override func viewDidMoveToWindow() {
            super.viewDidMoveToWindow()
            if window == nil {
                link?.invalidate()
                link = nil
            }
            else if link == nil {
                let link = displayLink(
                    target: ticker,
                    selector: #selector(FrameTicker.frame(_:))
                )
                link.add(to: .main, forMode: .common)
                self.link = link
                step(at: CACurrentMediaTime())
            }
        }

        private var pose = LogoMotion.Pose(lift: 0, tilt: 0)

        /// One display frame: place the piece for `time`, on
        /// `CACurrentMediaTime`'s clock. A test in a window past every display
        /// runs its frames itself.
        public func step(at time: CFTimeInterval) {
            place(LogoMotion.pose(at: time - delay, rise: rise))
        }

        func place(_ pose: LogoMotion.Pose) {
            self.pose = pose
            rotor.frame = bounds.offsetBy(dx: 0, dy: -pose.lift)
            // In this flipped view a positive angle turns clockwise on the
            // screen.
            rotor.frameCenterRotation = pose.tilt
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

    /// The logo piece's native view: the hosted drawing's view is lifted and
    /// turned by the display link.
    @_spi(Testing)
    public final class BobbingView: UIView {
        private let hosting: UIHostingController<AnyView>
        private var link: CADisplayLink?
        private lazy var ticker = FrameTicker { [weak self] time in
            self?.step(at: time)
        }
        var rise: CGFloat
        var delay: Double

        init(content: some View, rise: CGFloat, delay: Double) {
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
            // The piece's frame is its place; the transform lifts and turns
            // it about its middle.
            hosting.view.bounds = CGRect(origin: .zero, size: bounds.size)
            hosting.view.center = CGPoint(x: bounds.midX, y: bounds.midY)
        }

        public override func didMoveToWindow() {
            super.didMoveToWindow()
            if window == nil {
                link?.invalidate()
                link = nil
            }
            else if link == nil {
                let link = CADisplayLink(
                    target: ticker,
                    selector: #selector(FrameTicker.frame(_:))
                )
                link.add(to: .main, forMode: .common)
                self.link = link
                step(at: CACurrentMediaTime())
            }
        }

        /// One display frame: place the piece for `time`, on
        /// `CACurrentMediaTime`'s clock.
        public func step(at time: CFTimeInterval) {
            place(LogoMotion.pose(at: time - delay, rise: rise))
        }

        func place(_ pose: LogoMotion.Pose) {
            hosting.view.transform = CGAffineTransform(
                translationX: 0,
                y: -pose.lift
            )
            .rotated(by: pose.tilt * .pi / 180)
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
