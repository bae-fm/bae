import BaeKit
import Foundation
import OSLog

/// Work that SwiftUI does for a screen, which a UI test counts to learn that
/// a scroll or a drag reached no SwiftUI view. A view's body calls `did`
/// first thing, and the debug app of a UI test logs each call to the test's
/// log file, which the test reads back; any other app does nothing.
enum SwiftUIWork: String {
    /// The body of an artist's section in the grouped album grid ran.
    case gridSection
    /// The body of the full player's screen ran.
    case fullPlayer
    /// The body of a screen's swipe back ran.
    case swipeBack
    /// The body of the person title in a person page's bar ran.
    case personBarTitle

    /// Records that `work` ran once.
    @inline(__always)
    static func did(_ work: SwiftUIWork) {
        #if DEBUG
        guard isCounted else { return }
        logger.debug(work.rawValue)
        #endif
    }

    #if DEBUG
    private static let logger = Logger.bae("SwiftUIWork")
    private static let isCounted = AppRuntime.isUITesting(
        environment: ProcessInfo.processInfo.environment
    )
    #endif
}
