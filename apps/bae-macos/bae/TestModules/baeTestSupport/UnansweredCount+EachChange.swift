import BaeKitStore
import Observation

extension UnansweredCount {
    /// Runs `observe` after each change of how many commands run, once the
    /// change is made, for a value that a wait which reads the count later can
    /// miss.
    @MainActor
    public func afterEachChangeOfCommands(
        _ observe: @escaping @MainActor () -> Void
    ) {
        withObservationTracking {
            _ = commandsRunning
        } onChange: {
            // The count tells of a change on the main thread, once it is made.
            MainActor.assumeIsolated {
                observe()
                self.afterEachChangeOfCommands(observe)
            }
        }
    }
}
