import BaeKit
import BaeKitViews
import SwiftUI
import UIKit

extension View {
    /// Let a swipe from the screen's leading edge close a screen pushed on a
    /// navigation stack whose system bar is hidden, as iOS does for a screen
    /// with the system's bar, or run `iosBack` on a screen that sets it: the
    /// screen follows the finger, and goes back when the swipe ends past a
    /// third of its width or is thrown past half. Sets `goBack` to run what
    /// the swipe runs, for the screen's back button.
    func iosSwipeBack(_ goBack: IosBack) -> some View {
        modifier(IosSwipeBack(goBack: goBack))
    }
}

extension View {
    /// Set what going back does on a screen that no navigation stack pushed,
    /// such as a step of a flow that takes the place of the screen it
    /// started from: its back button and its edge swipe run `back`.
    public func iosBack(_ back: @escaping () -> Void) -> some View {
        modifier(IosBackInstall(back: back))
    }
}

/// What going back runs. One object for as long as the screen shows:
/// SwiftUI cannot compare closures, so a closure in the environment or in the
/// bar would rerun the views that read it each time it was made again.
@MainActor
final class IosBack {
    var run: () -> Void = {}
}

private struct IosBackInstall: ViewModifier {
    let back: () -> Void

    @State
    private var installed = IosBack()

    func body(content: Content) -> some View {
        installed.run = back
        return content.environment(\.iosBack, installed)
    }
}

extension EnvironmentValues {
    /// Nil on a pushed screen, which going back closes.
    @Entry
    var iosBack: IosBack?
}

/// The swipe back reads the finger in UIKit: a pan recognizer on the screen's
/// own hosting view moves that view with the finger, so no frame of the swipe
/// reaches a SwiftUI view. SwiftUI's part is one background view that holds
/// what going back runs, and its body runs when that changes.
private struct IosSwipeBack: ViewModifier {
    @CountsBody(IosSwipeBack.self)
    private var countsBody

    let goBack: IosBack

    @Environment(\.isPresented)
    private var isPresented
    @Environment(\.dismiss)
    private var dismiss
    @Environment(\.iosBack)
    private var iosBack

    func body(content: Content) -> some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        goBack.run = {
            if let iosBack {
                iosBack.run()
            }
            else {
                dismiss()
            }
        }
        return content.background {
            IosSwipeBackView(isEnabled: isPresented || iosBack != nil, back: goBack.run)
        }
    }
}

/// A view behind a screen, whose pan recognizer is on the hosting view of the
/// screen it is in.
private struct IosSwipeBackView: UIViewRepresentable {
    let isEnabled: Bool
    let back: () -> Void

    func makeUIView(context _: Context) -> IosSwipeBackAnchor {
        IosSwipeBackAnchor()
    }

    func updateUIView(_ anchor: IosSwipeBackAnchor, context _: Context) {
        anchor.swipe.isEnabled = isEnabled
        anchor.back = back
    }
}

/// The view that puts the swipe's recognizer on the screen's hosting view
/// while it is in a window, and takes it off after.
final class IosSwipeBackAnchor: UIView, UIGestureRecognizerDelegate {
    let swipe = IosEdgePan()
    var back: () -> Void = {}
    private weak var screen: UIView?

    /// How far from the leading edge a swipe may start.
    private static var edge: CGFloat { 24 }

    override init(frame: CGRect) {
        super.init(frame: frame)
        isUserInteractionEnabled = false
        swipe.addTarget(self, action: #selector(swiped(_:)))
        swipe.delegate = self
        swipe.cancelsTouchesInView = false
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    override func didMoveToWindow() {
        super.didMoveToWindow()
        screen?.removeGestureRecognizer(swipe)
        screen?.transform = .identity
        screen = nil
        guard window != nil else { return }
        guard let host = hostingView else {
            preconditionFailure("a screen in a window has a view controller above it")
        }
        host.addGestureRecognizer(swipe)
        screen = host
    }

    /// The view of the view controller that shows this view's screen.
    private var hostingView: UIView? {
        var responder: UIResponder? = next
        while let current = responder {
            if let controller = current as? UIViewController {
                return controller.view
            }
            responder = current.next
        }
        return nil
    }

    /// A right-to-left layout mirrors the screen, so a swipe moves it toward
    /// its trailing edge, which is to the left there.
    private var direction: CGFloat {
        effectiveUserInterfaceLayoutDirection == .rightToLeft ? -1 : 1
    }

    /// Whether the drag started at the leading edge and moves across more
    /// than down.
    override func gestureRecognizerShouldBegin(_: UIGestureRecognizer) -> Bool {
        guard let screen else { return false }
        let start = swipe.start.x
        let fromLeading = direction > 0 ? start : screen.bounds.width - start
        let velocity = swipe.velocity(in: screen)
        return fromLeading <= Self.edge && abs(velocity.x) > abs(velocity.y)
            && velocity.x * direction > 0
    }

    /// The swipe runs beside the screen's own gestures.
    func gestureRecognizer(
        _: UIGestureRecognizer,
        shouldRecognizeSimultaneouslyWith _: UIGestureRecognizer
    ) -> Bool {
        true
    }

    /// The screen follows the finger, and goes back when the swipe ends past
    /// a third of its width or is thrown past half.
    @objc
    private func swiped(_ swipe: UIPanGestureRecognizer) {
        guard let screen else { return }
        let moved = max(0, swipe.translation(in: screen).x * direction)
        switch swipe.state {
        case .changed:
            follow(moved)
        case .ended:
            release(moved: moved, thrown: swipe.thrownTranslation(in: screen).x * direction)
        case .cancelled, .failed:
            screen.transform = .identity
        default:
            break
        }
    }

    /// The screen the swipe moves, which the anchor has while it is in a
    /// window, the only time a swipe reaches it.
    private var placed: UIView {
        guard let screen else {
            preconditionFailure("a swipe moves the screen of an anchor in a window")
        }
        return screen
    }

    /// Moves the screen `moved` points toward its trailing edge, under a
    /// finger that has moved that far.
    func follow(_ moved: CGFloat) {
        placed.transform = CGAffineTransform(translationX: moved * direction, y: 0)
    }

    /// Puts the screen back in place, and goes back when the swipe that let
    /// go had moved it past a third of its width (`moved`), or would throw
    /// it past half (`thrown`).
    func release(moved: CGFloat, thrown: CGFloat) {
        let screen = placed
        screen.transform = .identity
        if moved > screen.bounds.width / 3 || thrown > screen.bounds.width / 2 {
            back()
        }
    }
}

/// A pan that remembers where its first touch landed, which the pan's own
/// location no longer says once the finger has moved far enough to start it.
final class IosEdgePan: UIPanGestureRecognizer {
    private(set) var start = CGPoint.zero

    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent) {
        if let touch = touches.first, let view {
            start = touch.location(in: view)
        }
        super.touchesBegan(touches, with: event)
    }
}
