import Foundation

extension Wait {
    /// What a grid test waited for did not happen within its limit.
    struct Overdue: Error, CustomStringConvertible {
        let what: String
        let seconds: Double

        var description: String {
            "waited \(seconds) s for \(what)"
        }
    }

    /// Return once `condition` holds, as `until(notices:_:)` does, or throw
    /// `Overdue` naming `what` when `seconds` have passed first: an event
    /// the app announces comes within the longest spring and a margin, so a
    /// test whose event does not come fails after that and says what it
    /// waited for, in place of waiting out the hang guard.
    @MainActor
    static func until(
        _ what: @autoclosure () -> String,
        within seconds: Double = 5,
        _ condition: @MainActor () -> Bool
    ) async throws {
        let deadline = ContinuousClock.now.advanced(by: .seconds(seconds))
        try await until(notices: [Notice(deadline: deadline)]) {
            if condition() { return true }
            if ContinuousClock.now >= deadline {
                throw Overdue(what: what(), seconds: seconds)
            }
            return false
        }
    }
}

extension Wait.Notice {
    /// The moment `deadline` comes.
    init(deadline: ContinuousClock.Instant) {
        listen = { fire in
            let timer = Task {
                do {
                    try await Task.sleep(until: deadline, clock: .continuous)
                    fire()
                }
                catch {}
            }
            return Wait.Listener { timer.cancel() }
        }
    }
}
