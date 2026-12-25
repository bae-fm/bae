import BaeKitStore

/// The continuation of a task that waits for what something else brings, such
/// as the end of a write or the person's answer. In a debug build the task's
/// command does not count from when this is made until it resumes the task
/// (`UnansweredCommand`). The command counts again first and the task goes on
/// after, so that no moment comes between the two when nothing counts.
struct CommandContinuation<Value> {
    private let continuation: CheckedContinuation<Value, Never>
    #if DEBUG
        private let command = UnansweredCommand.current
    #endif

    init(_ continuation: CheckedContinuation<Value, Never>) {
        self.continuation = continuation
        #if DEBUG
            command?.changeWaits(by: 1)
        #endif
    }

    func resume(returning value: sending Value) {
        #if DEBUG
            command?.changeWaits(by: -1)
        #endif
        continuation.resume(returning: value)
    }
}
