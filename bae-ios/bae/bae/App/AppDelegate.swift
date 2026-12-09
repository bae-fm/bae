import UIKit

/// The app's delegate, which SwiftUI makes as the app launches: it makes what
/// the app shows, which the app's scenes read from it.
@MainActor
final class AppDelegate: NSObject, UIApplicationDelegate {
    /// What the app shows, from the launch through each library it opens.
    let holder = BaeApp.makeHolder()

    #if DEBUG
    // periphery:ignore - called by baeAppTests, which periphery doesn't scan
    /// `holder`, for the app's hosted tests (baeAppTests): the application's
    /// delegate is SwiftUI's, which passes this message on to this one.
    @objc
    func sessionHolder() -> AnyObject {
        holder
    }
    #endif
}
