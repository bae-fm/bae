import BaeKitConcurrency
import BaeKitServices
import BaeKitStore

/// A list's arrow presses, which run one at a time, each after a read that
/// says where it goes, so that a held key moves as fast as core answers.
@MainActor
public final class KeyStep {
    private let task = CancellableTaskSlot()
    private var isRunning = false
    /// The newest press that arrived while a press ran, which runs next.
    private var waiting: ArrowPress?
    /// Counts a running press as a command.
    private let unanswered: UnansweredCount?

    public init(counting unanswered: UnansweredCount?) {
        self.unanswered = unanswered
    }

    /// Run `press` with `step`, or keep it, in place of any press that waits
    /// already, while another runs. `step` returns whether it moved: one that
    /// finds no release or fails drops the press that waits.
    public func press(
        _ press: ArrowPress,
        step: @escaping @MainActor (ArrowPress) async -> Bool
    ) {
        guard !isRunning else {
            waiting = press
            return
        }
        isRunning = true
        task.replace(counting: unanswered) { [weak self] in
            var next = press
            while await step(next), !Task.isCancelled,
                let waited = self?.waiting
            {
                self?.waiting = nil
                next = waited
            }
            // `drop` has reset the state of a cancelled press.
            guard !Task.isCancelled else { return }
            self?.isRunning = false
            self?.waiting = nil
        }
    }

    /// Drop the press that runs and the one that waits: the person did
    /// something that replaces them, or their list is gone.
    public func drop() {
        task.cancel()
        isRunning = false
        waiting = nil
    }
}
