import BaeKit
import BaeKitStore

/// Why an attempt to restore or join a library stopped. It compares, so that
/// clearing it again tells no screen of a change.
struct AttemptFailure: Equatable {
    let shown: DisplayError
    /// The computer that keeps the library did not answer.
    private(set) var computerAway = false

    init(shown: DisplayError) {
        self.shown = shown
    }

    /// The failure of an attempt that threw `error`; nil when core says the
    /// error has nothing to show: a cancellation.
    init?(_ error: any Error) {
        guard let shown = DisplayError(error) else { return nil }
        self.init(shown: shown)
        if let error = error as? BridgeError,
            case .Diagnostic(.storage(failure: .computerNotReached), _, _) =
                error
        {
            computerAway = true
        }
    }
}
