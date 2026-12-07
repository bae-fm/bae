import SwiftUI

/// Work that SwiftUI does for a screen, which a test counts to learn that
/// a scroll or a drag reached no SwiftUI view.
enum SwiftUIWork {
    /// The body of an artist's section in the grouped album grid ran.
    case gridSection
    /// The body of the full player's screen ran.
    case fullPlayer
    /// The body of a screen's swipe back ran.
    case swipeBack
    /// The body of the person title in a person page's bar ran.
    case personBarTitle
}

/// Counts each run of a `SwiftUIWork`, for a test that hosts a screen with
/// a log of its own in the screen's environment and reads the counts back.
/// A view's body calls `did` first thing; the app's own screens have no log.
@MainActor
final class SwiftUIWorkLog {
    private var runs: [SwiftUIWork: Int] = [:]

    /// Records that `work` ran once.
    func did(_ work: SwiftUIWork) {
        runs[work, default: 0] += 1
    }

    /// How many times `work` has run.
    func count(_ work: SwiftUIWork) -> Int {
        runs[work, default: 0]
    }
}

extension EnvironmentValues {
    /// Where a view's body records that it ran; nil outside a test.
    @Entry
    var swiftUIWork: SwiftUIWorkLog?
}
