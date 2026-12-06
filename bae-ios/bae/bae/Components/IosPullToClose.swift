import SwiftUI
import UIKit

/// A card that the person pulls down to close it: the card follows the
/// finger, and `close` runs when the pull ends past `closingPull` or is
/// thrown past it. A pan recognizer of the container reads the finger and
/// moves the card's hosting view, so no frame of the pull reaches a SwiftUI
/// view; SwiftUI draws the card's content once, and again when what the
/// content shows changes.
///
/// The card's content runs in a hosting view of its own, with the
/// environment of the view that holds the card.
struct IosPullToClose<Content: View>: UIViewControllerRepresentable {
    let close: () -> Void
    @ViewBuilder
    let content: Content

    func makeUIViewController(context: Context) -> IosPullToCloseController {
        let controller = IosPullToCloseController()
        update(controller, context: context)
        return controller
    }

    func updateUIViewController(
        _ controller: IosPullToCloseController,
        context: Context
    ) {
        update(controller, context: context)
    }

    private func update(_ controller: IosPullToCloseController, context: Context) {
        controller.close = close
        let environment = context.environment
        controller.host.rootView = AnyView(
            content.transformEnvironment(\.self) { $0 = environment }
        )
    }
}

final class IosPullToCloseController: UIViewController, UIGestureRecognizerDelegate {
    let host = UIHostingController(rootView: AnyView(EmptyView()))
    var close: () -> Void = {}
    private let pull = UIPanGestureRecognizer()

    /// How far a pull must go, or how far it is thrown, to close the card.
    private static var closingPull: CGFloat { 120 }
    /// How many seconds of its speed the finger's throw carries on, as a
    /// scroll view's normal deceleration does.
    private static var glide: CGFloat { 0.5 }

    override func viewDidLoad() {
        super.viewDidLoad()
        host.view.backgroundColor = .clear
        addChild(host)
        host.view.frame = view.bounds
        host.view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        view.addSubview(host.view)
        host.didMove(toParent: self)
        pull.addTarget(self, action: #selector(pulled(_:)))
        pull.delegate = self
        pull.cancelsTouchesInView = false
        view.addGestureRecognizer(pull)
    }

    /// Only a drag that moves down, more than across, pulls the card, so a
    /// slider's drag across it stays the slider's.
    func gestureRecognizerShouldBegin(_: UIGestureRecognizer) -> Bool {
        let velocity = pull.velocity(in: view)
        return velocity.y > abs(velocity.x)
    }

    /// The pull runs beside the card's own gestures.
    func gestureRecognizer(
        _: UIGestureRecognizer,
        shouldRecognizeSimultaneouslyWith _: UIGestureRecognizer
    ) -> Bool {
        true
    }

    @objc
    private func pulled(_ pull: UIPanGestureRecognizer) {
        let down = max(0, pull.translation(in: view).y)
        switch pull.state {
        case .changed:
            host.view.transform = CGAffineTransform(translationX: 0, y: down)
        case .ended:
            if down + pull.velocity(in: view).y * Self.glide > Self.closingPull {
                close()
            }
            else {
                settle()
            }
        case .cancelled, .failed:
            settle()
        default:
            break
        }
    }

    /// The card back to its place, as SwiftUI's snappy spring moves it.
    private func settle() {
        UIView.animate(
            withDuration: 0.35,
            delay: 0,
            usingSpringWithDamping: 0.9,
            initialSpringVelocity: 0,
            options: [.allowUserInteraction]
        ) {
            self.host.view.transform = .identity
        }
    }
}
