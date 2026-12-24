import BaeKit
import Observation

/// What a live read returned, a value or why it failed, with the key the
/// read asked for.
public struct Shown<Key, Value> {
    public let key: Key
    public let value: Value
}

/// One live read that a screen asks for by a key, such as a member id or a
/// place, while the screen shows it. Asking for another key replaces the
/// read, and `shown` keeps the last value until the new read returns its
/// first, so the screen compares `shown.key` when it must not draw another
/// key's value. A failed read shows as `failure` until the read of the same
/// key answers.
@MainActor
@Observable
public final class KeyedRead<Key: Equatable & Sendable, Value> {
    /// The value the read returned last, with the key it asked for; nil
    /// before the first read returns and after `hide`.
    public private(set) var shown: Shown<Key, Value>?
    /// Why the read of its key failed, until that read answers again.
    public var failure: DisplayError? { failed?.value }
    /// The failure of a read, with the key that read asked for.
    private var failed: Shown<Key, DisplayError>?
    /// The key the screen asks to read, until `stop` or `hide`.
    @ObservationIgnored
    private(set) var key: Key?
    @ObservationIgnored
    private var subscription: AnyObject?

    public init() {}

    /// Read `key` through `subscribe`, which starts the read, hands each
    /// value it returns to the first closure it is given and each failed read
    /// to the second, and returns what keeps the read running. Asking again
    /// for the key that runs changes nothing. The failure of another key's
    /// read goes.
    func show(
        _ key: Key,
        subscribe: (
            _ answer: @escaping @MainActor @Sendable (Value) -> Void,
            _ fail: @escaping @MainActor @Sendable (any Error) -> Void
        ) throws -> AnyObject
    ) throws {
        guard self.key != key || subscription == nil else { return }
        subscription = nil
        self.key = key
        if let failed, failed.key != key { self.failed = nil }
        subscription = try subscribe(
            { [weak self] value in
                // A value of a read that another key replaced is dropped.
                guard let self, self.key == key else { return }
                shown = Shown(key: key, value: value)
                if failed != nil { failed = nil }
            },
            { [weak self] error in self?.fail(error, reading: key) }
        )
    }

    /// Keep why the read of `key` failed, or could not start.
    func fail(_ error: any Error, reading key: Key) {
        // A failure of a read that another key replaced is dropped.
        guard self.key == key else { return }
        failed = DisplayError(error).map { Shown(key: key, value: $0) }
    }

    /// End the read and keep what it returned, while another screen covers
    /// the one that shows it.
    func stop() {
        subscription = nil
        key = nil
    }

    /// End the read once its sheet closes. What it returned stays, for the
    /// sheet to show until it is gone, and its failure goes.
    func close() {
        stop()
        if failed != nil { failed = nil }
    }

    /// End the read and forget what it returned, once no screen shows it. It
    /// writes only what it clears: a write that changes nothing would still
    /// run each view that reads `shown` or `failure`.
    func hide() {
        close()
        if shown != nil { shown = nil }
    }
}
