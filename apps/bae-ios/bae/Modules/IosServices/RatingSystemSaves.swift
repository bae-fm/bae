import BaeKit
import Observation

/// The rating systems the app is saving. It lasts as long as the session, so
/// a choices screen opened again during a save still keeps its choices off.
@MainActor
@Observable
public final class RatingSystemSaves {
    public private(set) var saving: Set<BridgeRatedItems> = []

    nonisolated init() {}

    public func begin(_ items: BridgeRatedItems) {
        saving.insert(items)
    }

    public func end(_ items: BridgeRatedItems) {
        saving.remove(items)
    }
}
