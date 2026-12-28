import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI
import UIKit

/// The progress ring: it fills as far as a stream of shares has come or as a
/// plain share says, or turns its arc, in the accent. SwiftUI places it once,
/// and a stream's value never reruns SwiftUI's update. It is decoration:
/// VoiceOver reads nothing for it, and the view it is in names what it stands
/// for. `onStage` draws it in the dark colours, on the lightbox's stage,
/// which stays dark in both appearances.
public struct IosProgressRing: UIViewRepresentable {
    /// How far across the ring is, as far as the system's spinner is.
    public nonisolated static let side: CGFloat = 20

    @Environment(\.accentChoice)
    private var accent
    @Environment(\.colorScheme)
    private var colorScheme
    @Environment(\.clockNow)
    private var clockNow
    @Environment(\.accessibilityReduceMotion)
    private var reducesMotion
    private let content: RingShare
    private let onStage: Bool

    public init(_ content: RingShare, onStage: Bool = false) {
        self.content = content
        self.onStage = onStage
    }

    public func makeUIView(context _: Context) -> IosProgressRingView {
        IosProgressRingView()
    }

    public func updateUIView(_ view: IosProgressRingView, context _: Context) {
        let scheme = onStage ? .dark : colorScheme
        view.color(accent: accent.color(in: scheme), scheme: scheme)
        view.ring.holdsStill = clockNow != nil
        view.ring.reducesMotion = reducesMotion
        view.ring.show(content)
    }

    public static func dismantleUIView(
        _ view: IosProgressRingView,
        coordinator _: ()
    ) {
        view.ring.stopFollowing()
    }

    public func sizeThatFits(
        _: ProposedViewSize,
        uiView _: IosProgressRingView,
        context _: Context
    ) -> CGSize? {
        CGSize(width: Self.side, height: Self.side)
    }
}

/// The UIKit view of an `IosProgressRing`, whose layers the render server
/// glides and turns.
public final class IosProgressRingView: UIView {
    let ring = ProgressRingLayers()

    init() {
        super.init(frame: .zero)
        isAccessibilityElement = false
        isUserInteractionEnabled = false
        layer.addSublayer(ring.track)
        layer.addSublayer(ring.fill)
        // Core Animation drops a layer's animations while the app is in the
        // background.
        NotificationCenter.default.addObserver(
            self,
            selector: #selector(enteredForeground),
            name: UIApplication.willEnterForegroundNotification,
            object: nil
        )
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override public func layoutSubviews() {
        super.layoutSubviews()
        ring.place(in: bounds)
    }

    override public func didMoveToWindow() {
        super.didMoveToWindow()
        ring.restartTurn()
    }

    @objc
    private func enteredForeground() {
        ring.restartTurn()
    }

    /// Colors the track and the stroke for `scheme`, the appearance SwiftUI
    /// draws the ring in. A layer's color does not follow the view's traits,
    /// which can be another appearance's while SwiftUI updates the view.
    func color(accent: Color, scheme: ColorScheme) {
        let traits = UITraitCollection(
            userInterfaceStyle: scheme == .dark ? .dark : .light
        )
        ring.track.strokeColor =
            UIColor(Theme.hairline).resolvedColor(with: traits).cgColor
        ring.fill.strokeColor = UIColor(accent).cgColor
    }
}
