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
        // A nil suite name stands for the app's own preferences, which none
        // of the reads and writes of a key below reaches. Foundation refuses
        // only the app's bundle id and the global domain as a name.
        // swiftlint:disable:next force_unwrapping
        super.init(suiteName: nil)!
    }

    public override func object(forKey defaultName: String) -> Any? {
        lock.withLock { values[defaultName] }
    }

    public override func string(forKey defaultName: String) -> String? {
        object(forKey: defaultName) as? String
    }

    public override func array(forKey defaultName: String) -> [Any]? {
        object(forKey: defaultName) as? [Any]
    }

    public override func dictionary(
        forKey defaultName: String
    ) -> [String: Any]? {
        object(forKey: defaultName) as? [String: Any]
    }

    public override func data(forKey defaultName: String) -> Data? {
        object(forKey: defaultName) as? Data
    }

    public override func stringArray(forKey defaultName: String) -> [String]? {
        object(forKey: defaultName) as? [String]
    }

    public override func url(forKey defaultName: String) -> URL? {
        object(forKey: defaultName) as? URL
    }

    public override func integer(forKey defaultName: String) -> Int {
        number(forKey: defaultName)?.intValue ?? 0
    }

    public override func float(forKey defaultName: String) -> Float {
        number(forKey: defaultName)?.floatValue ?? 0
    }

    public override func double(forKey defaultName: String) -> Double {
        number(forKey: defaultName)?.doubleValue ?? 0
    }

    public override func bool(forKey defaultName: String) -> Bool {
        number(forKey: defaultName)?.boolValue ?? false
    }

    private func number(forKey key: String) -> NSNumber? {
        object(forKey: key) as? NSNumber
    }

    public override func set(_ value: Any?, forKey defaultName: String) {
        change(defaultName, to: value)
    }

    public override func set(_ value: Int, forKey defaultName: String) {
        change(defaultName, to: value)
    }

    public override func set(_ value: Float, forKey defaultName: String) {
        change(defaultName, to: value)
    }

    public override func set(_ value: Double, forKey defaultName: String) {
        change(defaultName, to: value)
    }

    public override func set(_ value: Bool, forKey defaultName: String) {
        change(defaultName, to: value)
    }

    public override func set(_ url: URL?, forKey defaultName: String) {
        change(defaultName, to: url)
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
