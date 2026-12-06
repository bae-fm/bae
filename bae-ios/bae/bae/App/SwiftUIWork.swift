import BaeKit
import OSLog
import SwiftUI

/// Work that SwiftUI does for a screen, which a UI test counts to learn that
/// a scroll or a drag reached no SwiftUI view.
enum SwiftUIWork: String {
    /// The body of an artist's section in the grouped album grid ran.
    case gridSection
    /// The body of the full player's screen ran.
    case fullPlayer
    /// The body of a screen's swipe back ran.
    case swipeBack
    /// The body of the person title in a person page's bar ran.
    case personBarTitle
}

/// Logs each run of a `SwiftUIWork` to the UI test's log file, which the test
/// reads back. A view's body calls `did` first thing, on the log the app puts
/// in the environment of a UI test's launch; any other launch has none.
struct SwiftUIWorkLog {
    private let logger = Logger.bae("SwiftUIWork")

    /// Records that `work` ran once.
    func did(_ work: SwiftUIWork) {
        logger.debug(work.rawValue)
    }
}

extension EnvironmentValues {
    /// Where a view's body records that it ran; nil outside a UI test.
    @Entry
    var swiftUIWork: SwiftUIWorkLog?
}
