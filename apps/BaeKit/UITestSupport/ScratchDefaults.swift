import Foundation

/// The preferences of one test, shot or preview. They start empty and are
/// kept in memory, so they leave nothing open and nothing saved outside the
/// process. A saved suite would leave its file in the Preferences folder, or,
/// saved in a temporary folder, leave that folder open in an iPhone
/// simulator's settings process, which may open only 256 files.
public final class ScratchDefaults: UserDefaults, @unchecked Sendable {
    private let lock = NSLock()
    private var values: [String: Any] = [:]

    public init() {
        // A nil suite name stands for the app's own preferences, which no
        // read or write of a key reaches: Foundation's typed ones, such as
        // `bool(forKey:)` and `set(_: Int, forKey:)`, call the overrides
        // below. Foundation refuses only the app's bundle id and the global
        // domain as a name.
        // swiftlint:disable:next force_unwrapping
        super.init(suiteName: nil)!
    }

    public override func object(forKey defaultName: String) -> Any? {
        lock.withLock { values[defaultName] }
    }

    public override func set(_ value: Any?, forKey defaultName: String) {
        change(defaultName, to: value)
    }

    public override func removeObject(forKey defaultName: String) {
        change(defaultName, to: nil)
    }

    /// Stores `value`, or removes the key for `nil`, and tells the observers
    /// of the key and of the preferences, as Foundation does for a suite.
    private func change(_ key: String, to value: Any?) {
        willChangeValue(forKey: key)
        lock.withLock { values[key] = value }
        didChangeValue(forKey: key)
        NotificationCenter.default.post(
            name: UserDefaults.didChangeNotification,
            object: self
        )
    }
}
