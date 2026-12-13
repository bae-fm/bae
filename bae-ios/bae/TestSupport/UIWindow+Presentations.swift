import UIKit

extension UIWindow {
    /// The controllers this window presents, from the first presented controller to
    /// the frontmost.
    public var presentedControllers: [UIViewController] {
        var controllers: [UIViewController] = []
        var presenter = rootViewController
        while let presented = presenter?.presentedViewController {
            controllers.append(presented)
            presenter = presented
        }
        return controllers
    }
}
