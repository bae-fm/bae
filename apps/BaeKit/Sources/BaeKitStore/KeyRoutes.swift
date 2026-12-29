import Foundation
import Observation

/// The native views following each key of one stream, each handed every new
/// value of its key on the main actor.
@MainActor
@Observable
final class KeyRoutes<Value: Sendable> {
    struct Route: Hashable, Sendable {
        let key: Data
        let id: Int
    }

    /// The keys that hold a value. Each key is observed on its own, through
    /// `holdsValue`, so the set itself is observed by nothing.
    @ObservationIgnored
    private var present: Set<Data>

    @ObservationIgnored
    private var byKey: [Data: [Int: (Value?) -> Void]] = [:]
    @ObservationIgnored
    private var nextId = 0

    nonisolated init(present: Set<Data>) {
        self.present = present
    }

    /// Whether `key` holds a value, under observation of that key alone: what
    /// observes it hears as the key gains or loses its value, and nothing of
    /// the values between or of other keys.
    subscript(holdsValue key: Data) -> Bool {
        access(keyPath: \.[holdsValue: key])
        return present.contains(key)
    }

    func add(_ key: Data, _ hand: @escaping (Value?) -> Void) -> Route {
        let route = Route(key: key, id: nextId)
        nextId += 1
        byKey[key, default: [:]][route.id] = hand
        return route
    }

    func remove(_ route: Route) {
        byKey[route.key]?.removeValue(forKey: route.id)
        if byKey[route.key]?.isEmpty == true {
            byKey.removeValue(forKey: route.key)
        }
    }

    /// Hand `value` to the views following `key`.
    func hand(_ value: Value?, to key: Data) {
        // Observers hear each mutation, so only a change is one.
        if present.contains(key) != (value != nil) {
            changePresence(of: key)
        }
        for hand in Array((byKey[key] ?? [:]).values) {
            hand(value)
        }
    }

    /// Hand every following view nothing: the stream ended.
    func handEveryKeyNothing() {
        for key in present {
            changePresence(of: key)
        }
        for hand in byKey.values.flatMap(\.values) {
            hand(nil)
        }
    }

    /// Have `key` hold a value if it holds none, and none if it holds one,
    /// telling what observes the key.
    private func changePresence(of key: Data) {
        withMutation(keyPath: \.[holdsValue: key]) {
            _ = present.formSymmetricDifference([key])
        }
    }
}
