import SwiftUI
import UIKit

extension View {
    /// Let a swipe from the screen's leading edge close a screen pushed on a
    /// navigation stack whose system bar is hidden, as iOS does for a screen
    /// with the system's bar.
    func iosSwipeBack() -> some View {
        background(IosSwipeBack().frame(width: 0, height: 0))
    }
}

/// A view controller with no view of its own that, once it is in a
/// navigation stack, has the stack's edge swipe close any screen above the
/// first.
private struct IosSwipeBack: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> SwipeBackController {
        SwipeBackController(gestureDelegate: context.coordinator)
    }

    func updateUIViewController(_: SwipeBackController, context _: Context) {}

    func makeCoordinator() -> SwipeBackDelegate {
        SwipeBackDelegate()
    }
}

private final class SwipeBackController: UIViewController {
    private let gestureDelegate: SwipeBackDelegate

    init(gestureDelegate: SwipeBackDelegate) {
        self.gestureDelegate = gestureDelegate
        super.init(nibName: nil, bundle: nil)
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError()
    }

    override func didMove(toParent parent: UIViewController?) {
        super.didMove(toParent: parent)
        adoptSwipe()
    }

    override func viewDidAppear(_ animated: Bool) {
        super.viewDidAppear(animated)
        adoptSwipe()
    }

    /// Have the navigation stack this screen is in take the swipe's
    /// delegate; nothing while the screen is in none.
    private func adoptSwipe() {
        guard let navigation = navigationController else { return }
        gestureDelegate.navigation = navigation
        navigation.interactivePopGestureRecognizer?.delegate = gestureDelegate
    }
}

/// The edge swipe's delegate: the swipe starts only while a screen is above
/// the stack's first.
private final class SwipeBackDelegate: NSObject, UIGestureRecognizerDelegate {
    weak var navigation: UINavigationController?

    func gestureRecognizerShouldBegin(_: UIGestureRecognizer) -> Bool {
        (navigation?.viewControllers.count ?? 0) > 1
    }
}
