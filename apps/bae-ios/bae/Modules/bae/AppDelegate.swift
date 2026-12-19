import IosApp
import UIKit

/// The app's delegate, which SwiftUI makes as the app launches: it makes what
/// the app shows, which the app's scenes read from it.
@MainActor
final class AppDelegate: NSObject, UIApplicationDelegate {
    /// What the app shows, from the launch through each library it opens.
    enum Launch {
        case session(AppSessionHolder)
        #if DEBUG
        case hostedFakeInteractions
        #endif
    }

    let launch = BaeApp.makeLaunch()

    override init() {
        super.init()
        #if DEBUG
        // Before AppKit finishes launching, so no window shows until the hosted
        // tests have put it on their display.
        AppRuntime.hideOnMacForUITesting(environment: ProcessInfo.processInfo.environment)
        #endif
    }

    #if DEBUG
    // periphery:ignore - the hosted test support calls this method
    /// The session for fixture-backed tests. SwiftUI forwards the message
    /// from the application's delegate to this one.
    @objc
    func sessionHolder() -> AnyObject? {
        if case .session(let holder) = launch { return holder }
        return nil
    }
    #endif
}
