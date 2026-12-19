import Foundation
import Observation

/// Whether the page has asked for the tiles of a section, which it does once
/// its sections arrive. A scene's wait reads it under observation tracking, so
/// marking it wakes the wait.
final class AskedReads: @unchecked Sendable, Observable {
    private let registrar = ObservationRegistrar()
    private let lock = NSLock()
    private var rows = false

    var hasRows: Bool {
        registrar.access(self, keyPath: \.hasRows)
        return lock.withLock { rows }
    }

    func mark() {
        registrar.withMutation(of: self, keyPath: \.hasRows) {
            lock.withLock { rows = true }
        }
    }
}
