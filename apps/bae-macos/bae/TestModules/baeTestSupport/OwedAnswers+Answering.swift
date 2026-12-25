import BaeKit
import FakeCore

@testable import ShotsHarness

extension OwedAnswers {
    /// Runs `call`, hands on its answer once the fake owes it, and returns
    /// what it answers. For a test of one call with no screen to settle.
    @MainActor
    public func answering<Value: Sendable>(
        _ call: @escaping @MainActor () async throws -> Value
    ) async throws -> Value {
        let running = Task { try await call() }
        try await Wait.until { self.owed == 1 }
        handOnNext()
        return try await running.value
    }
}
