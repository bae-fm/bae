import BaeKitConcurrency
import BaeKitServices
import BaeKitStore

/// A list's key presses, such as its arrow keys, which run one at a time, each
/// after a read that says where it goes, so that a held key moves as fast as
/// core answers.
@MainActor
public final class KeyStep<Press: Sendable> {
    private let task = CancellableTaskSlot()
    private var state = State.idle
    /// Counts a running press as a command.
    private let unanswered: UnansweredCount?

    public init(counting unanswered: UnansweredCount?) {
        self.unanswered = unanswered
    }

    /// Run `press` with `step`, or keep it, in place of any press that waits
    /// already, while another runs. `step` returns whether the press that waits
    /// runs after it: an arrow that finds no release or fails drops it.
    public func press(
        _ press: Press,
        step: @escaping @MainActor (Press) async -> Bool
    ) {
        if case .running = state {
            state = .running(waiting: press)
            return
        }
        state = .running(waiting: nil)
        task.replace(counting: unanswered) { [weak self] in
            var next = press
            while await step(next), !Task.isCancelled,
                let waited = self?.takeWaiting()
            {
                next = waited
            }
            // `drop` has reset the state of a cancelled press.
            guard !Task.isCancelled else { return }
            self?.state = .idle
        }
    }

    /// The press that waits, which no longer waits once taken.
    private func takeWaiting() -> Press? {
        guard case .running(let waiting?) = state else { return nil }
        state = .running(waiting: nil)
        return waiting
    }

    /// Drop the press that runs and the one that waits: the person did
    /// something that replaces them, or their list is gone.
    public func drop() {
        task.cancel()
        state = .idle
    }

    private enum State {
        case idle
        /// A press runs. `waiting` is the newest press that arrived
        /// meanwhile, which runs next.
        case running(waiting: Press?)
    }
}
