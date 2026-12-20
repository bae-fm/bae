import SwiftUI
import UIKit

/// A card that the person pulls down to close it: the card follows the
/// finger, and `close` runs when the pull ends past `closingPull` or is
/// thrown past it. A pan recognizer of the container reads the finger and
/// moves the card's hosting view, so no frame of the pull reaches a SwiftUI
/// view; SwiftUI draws the card's content once, and again when what the
/// content shows changes. The card's content moves as the sublayers of the
/// hosting view, and the hosting view stays in its place: UIKit computes a
/// view's safe area from where the view stands, so a view that moved below
/// the status bar would get a safe area of zero, and the content would lay out
/// again.
///
/// The card's content runs in a hosting view of its own, with the
/// environment of the view that holds the card.
public struct IosPullToClose<Content: View>: UIViewControllerRepresentable {
    let close: () -> Void
    @ViewBuilder
    let content: Content

    public init(
        close: @escaping () -> Void,
        @ViewBuilder content: () -> Content
    ) {
        self.close = close
        self.content = content()
    }

    public func makeUIViewController(context: Context) -> IosPullToCloseController {
        let controller = IosPullToCloseController()
        update(controller, context: context)
        return controller
    }

    public func updateUIViewController(
        _ controller: IosPullToCloseController,
        context: Context
    ) {
        update(controller, context: context)
    }

    private func update(_ controller: IosPullToCloseController, context: Context) {
        controller.close = close
        controller.host.show(content, environment: context.environment)
    }
}

public final class IosPullToCloseController: UIViewController, UIGestureRecognizerDelegate {
    let host = IosHostedContent()
    var close: () -> Void = {}
    private let pull = UIPanGestureRecognizer()

    /// How far a pull must go, or how far it is thrown, to close the card.
    private static var closingPull: CGFloat { 120 }

    public override func viewDidLoad() {
        super.viewDidLoad()
        host.embed(in: self)
        pull.addTarget(self, action: #selector(pulled(_:)))
        pull.delegate = self
        pull.cancelsTouchesInView = false
        view.addGestureRecognizer(pull)
    }

    /// Only a drag that moves down, more than across, pulls the card, so a
    /// slider's drag across it stays the slider's.
    public func gestureRecognizerShouldBegin(_: UIGestureRecognizer) -> Bool {
        let velocity = pull.velocity(in: view)
        return velocity.y > abs(velocity.x)
    }

    /// A drag that starts on one of the card's own controls stays that
    /// control's: the pull waits for the control's pan to fail, and never
    /// runs beside another gesture.
    public func gestureRecognizer(
        _: UIGestureRecognizer,
        shouldRequireFailureOf other: UIGestureRecognizer
    ) -> Bool {
        other is UIPanGestureRecognizer
    }

    @objc
    private func pulled(_ pull: UIPanGestureRecognizer) {
        switch pull.state {
        case .changed:
            follow(max(0, pull.translation(in: view).y))
        case .ended:
            release(thrown: pull.thrownTranslation(in: view).y)
        case .cancelled, .failed:
            settle()
        default:
            break
        }
    }

    /// Moves the card `down` points, under a finger that has pulled that
    /// far.
    func follow(_ down: CGFloat) {
        host.view.layer.removeAnimation(forKey: Self.settleKey)
        host.view.layer.sublayerTransform = CATransform3DMakeTranslation(0, down, 0)
    }

    /// Closes the card when the pull that let go would throw it past
    /// `closingPull` (`thrown`), and otherwise puts it back.
    func release(thrown: CGFloat) {
        if thrown > Self.closingPull {
            close()
        }
        else {
            settle()
        }
    }

    /// The card back to its place, as SwiftUI's snappy spring moves it. A
    /// layer animation moves the sublayers, because a view animation block
    /// animates a view's own properties only.
    private func settle() {
        let layer = host.view.layer
        let shown = layer.presentation()?.sublayerTransform ?? layer.sublayerTransform
        layer.sublayerTransform = CATransform3DIdentity
        let spring = CASpringAnimation(keyPath: "sublayerTransform")
        spring.fromValue = NSValue(caTransform3D: shown)
        spring.toValue = NSValue(caTransform3D: CATransform3DIdentity)
        spring.mass = 1
        spring.stiffness = 300
        spring.damping = 2 * (300 as CGFloat).squareRoot() * 0.9
        spring.duration = spring.settlingDuration
        layer.add(spring, forKey: Self.settleKey)
    }

    private static var settleKey: String { "settle" }
}
