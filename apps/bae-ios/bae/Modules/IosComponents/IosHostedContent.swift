import SwiftUI
import UIKit

/// SwiftUI content in a hosting view of its own, which a UIKit view moves or
/// fades without SwiftUI drawing the content again.
final class IosHostedContent: UIHostingController<AnyView> {
    init() {
        super.init(rootView: AnyView(EmptyView()))
    }

    @available(*, unavailable)
    required init?(coder _: NSCoder) {
        fatalError("init(coder:) is not used")
    }

    /// Draws `content` with `environment`, the environment of the view that
    /// holds the hosting view's controller.
    func show(_ content: some View, environment: EnvironmentValues) {
        // SwiftUI can start requesting elements after the child joins the window.
        // Keep that host's live setting when copying the outer environment.
        rootView = AnyView(
            content.transformEnvironment(\.self) { local in
                let accessibilityEnabled = local.accessibilityEnabled
                local = environment
                local.accessibilityEnabled = accessibilityEnabled
            }
        )
    }

    /// Puts the hosting view over the whole of `parent`'s view.
    func embed(in parent: UIViewController) {
        view.backgroundColor = .clear
        parent.addChild(self)
        view.frame = parent.view.bounds
        view.autoresizingMask = [.flexibleWidth, .flexibleHeight]
        parent.view.addSubview(view)
        didMove(toParent: parent)
    }
}
