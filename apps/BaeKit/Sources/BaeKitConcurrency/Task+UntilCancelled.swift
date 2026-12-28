extension Task where Success == Never, Failure == Never {
    /// Suspends until the current task is cancelled, for work that holds
    /// something for as long as the task that asked for it runs.
    public static func untilCancelled() async {
        let cancelled = OneAnswer<Void>()
        await withTaskCancellationHandler {
            await cancelled.value
        } onCancel: {
            cancelled.give(())
        }
    }

    /// A wait that ends only by throwing `CancellationError` when its task is
    /// cancelled, for a fake or preview of a call that never answers.
    public static func neverAnswers() async throws -> Never {
        await untilCancelled()
        throw _Concurrency.CancellationError()
    }
}
