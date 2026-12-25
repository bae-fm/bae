import BaeKitStore

/// Starts the tasks of the changes the person makes to what a form edits, and
/// records each change, from the call that starts its task until that task
/// ends, for what waits for the form's changes.
public struct ChangeTasks: Sendable {
    /// Records a change made, and returns what records its end.
    private let press:
        @MainActor @Sendable () -> @MainActor @Sendable () -> Void

    public init(
        press:
            @escaping @MainActor @Sendable () ->
            @MainActor @Sendable () -> Void
    ) {
        self.press = press
    }

    /// The tasks of a form whose changes nothing waits for.
    public static var uncounted: ChangeTasks {
        ChangeTasks { {} }
    }

    /// Runs `change` as `UnansweredCommand.task` runs a command.
    @MainActor
    @discardableResult
    public func start<Value: Sendable>(
        counting unanswered: UnansweredCount?,
        _ change: sending @escaping @MainActor () async -> Value
    ) -> Task<Value, Never> {
        let ended = press()
        return UnansweredCommand.task(counting: unanswered) {
            defer { ended() }
            return await change()
        }
    }
}
