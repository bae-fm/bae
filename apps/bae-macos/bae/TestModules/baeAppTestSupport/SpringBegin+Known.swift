@testable import MacComponents

extension SpringBegin {
    /// Returns once the time is known.
    @MainActor
    func known() async {
        await withCheckedContinuation { continuation in
            whenKnown { _ in continuation.resume() }
        }
    }
}
