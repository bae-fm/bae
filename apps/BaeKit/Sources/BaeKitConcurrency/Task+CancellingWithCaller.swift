extension Task where Failure == Never {
    /// Waits for the task's value, and cancels the task when the caller is
    /// cancelled. The wait runs on the caller's actor, so a caller that is
    /// cancelled already cancels the task before the task can start there.
    public func valueCancellingWithCaller(
        isolation: isolated (any Actor)? = #isolation
    ) async -> Success {
        await withTaskCancellationHandler {
            await value
        } onCancel: {
            cancel()
        }
    }
}

extension Task where Failure == any Error {
    /// The same wait, for a task that can throw.
    public func valueCancellingWithCaller(
        isolation: isolated (any Actor)? = #isolation
    ) async throws -> Success {
        try await withTaskCancellationHandler {
            try await value
        } onCancel: {
            cancel()
        }
    }
}
