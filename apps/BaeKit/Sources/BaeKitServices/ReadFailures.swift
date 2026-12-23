import BaeKit
import Observation

/// Why each of a store's reads failed, each until its read answers again.
/// `Read` names the reads, in the order their failures show.
@MainActor
@Observable
final class ReadFailures<Read: CaseIterable & Hashable> {
    private var errors: [Read: DisplayError] = [:]
    private let logger: BaeLogger

    /// `logger` is the store's, which each failed read reaches.
    init(logger: BaeLogger) {
        self.logger = logger
    }

    /// Why the first of the failed reads failed, while one has.
    var first: DisplayError? {
        Read.allCases.lazy.compactMap { self.errors[$0] }.first
    }

    func fail(_ error: any Error, in read: Read) {
        logger.error(
            "\(String(describing: read)) read failed: \(String(reflecting: error))"
        )
        errors[read] = DisplayError(error)
    }

    /// `read` has no failure any more. It writes only a failure it clears:
    /// a write that changes nothing would still run each view that reads
    /// `first`.
    func answered(_ read: Read) {
        if errors[read] != nil { errors[read] = nil }
    }
}
