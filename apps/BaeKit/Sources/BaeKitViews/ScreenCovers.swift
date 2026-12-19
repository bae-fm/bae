import Observation
import SwiftUI

/// The full-screen covers that show over a window's screens, one over
/// another: each screen and sheet under the top one is covered. The read
/// tasks of `View+ReadTask.swift` start nothing while a cover is over their
/// view and run again when it closes, as when a push hides a screen and Back
/// shows it. A view reads whether it is covered through Observation, so a
/// cover that opens or closes runs only the bodies of the views that read it.
@MainActor
@Observable
public final class ScreenCovers {
    /// The level of each cover that shows, the first one over the screens at
    /// 1. A cover that replaces another can show before the other closes.
    private var levels: [ObjectIdentifier: Int] = [:]

    public init() {}

    /// The level of the top cover that shows, 0 while none shows.
    var top: Int { levels.values.max() ?? 0 }

    /// The cover `shown` shows at `level`.
    public func showing(_ shown: ShownCover, level: Int) {
        levels[ObjectIdentifier(shown)] = level
    }

    /// The cover `shown` closed, which uncovers what is under it.
    public func closed(_ shown: ShownCover) {
        levels[ObjectIdentifier(shown)] = nil
    }
}

/// One showing of a cover's content, which `ScreenCovers` counts while it
/// shows.
public final class ShownCover {
    public init() {}
}

/// Where a view stands under its window's full-screen covers: the covers its
/// screens share, and how many covers show under the view, 0 on the screens
/// and their sheets and 1 in the first cover's content.
public struct CoverPlace: Equatable {
    public let covers: ScreenCovers?
    public let level: Int

    public init(covers: ScreenCovers?, level: Int) {
        self.covers = covers
        self.level = level
    }

    /// Whether a cover over the view's level shows.
    @MainActor
    var isCovered: Bool { (covers?.top ?? 0) > level }

    public static func == (lhs: CoverPlace, rhs: CoverPlace) -> Bool {
        lhs.covers === rhs.covers && lhs.level == rhs.level
    }
}

extension EnvironmentValues {
    /// Where the view stands under its window's full-screen covers; no
    /// covers for a view whose window has none, as on the Mac and in a shot.
    @Entry
    public var coverPlace = CoverPlace(covers: nil, level: 0)
}
