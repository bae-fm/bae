import UIKit

extension UIApplication {
    /// The window of the app that is key, across its scenes.
    public var keyWindowOfScenes: UIWindow? {
        connectedScenes
            .compactMap { $0 as? UIWindowScene }
            .flatMap(\.windows)
            .first { $0.isKeyWindow }
    }
}
