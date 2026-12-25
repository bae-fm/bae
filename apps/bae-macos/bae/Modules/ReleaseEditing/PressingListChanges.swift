import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices

/// The changes to one list of the pressing, its labels or its barcodes, that
/// core has yet to answer.
///
/// Each change takes its turn in the queue of the pressing's writes as the
/// person makes it, so that they go to core one at a time. A change names its
/// row by the id core gave it, so it reaches that row whatever the writes
/// before it did to the list, and core refuses text for a row that is gone.
@MainActor
final class PressingListChanges {
    /// How many changes core has yet to answer, the ones that wait their turn
    /// included.
    private var waiting = 0
    /// How many changes core has refused, or were not sent.
    private var refused = 0

    /// Runs `write`, which sends one change of the list, in a turn of
    /// `writer`'s list writes taken now.
    func send(
        through writer: ReleaseFieldWriter,
        counting unansweredCount: UnansweredCount?,
        write: @escaping @MainActor () async -> CommitAnswer
    ) async -> CommitAnswer {
        writer.listChanging()
        waiting += 1
        let change = writer.listWrites.enqueue(
            counting: unansweredCount,
            refusal: CommitAnswer.notStored
        ) { [self] in
            let answer = await write()
            waiting -= 1
            // A change that later text replaced is cancelled: the later one
            // carries its text, and core refused nothing the person still
            // asks for.
            if answer != .stored, !Task.isCancelled { refused += 1 }
            return answer
        }
        return await withTaskCancellationHandler {
            await change.value
        } onCancel: {
            change.cancel()
        }
    }

    /// Ends once core has answered each change sent so far; `nil` while none
    /// waits for an answer. It answers `notStored` when one of them was not
    /// stored, so that what waits to save does not go on. `writes` is the
    /// queue the changes were sent in.
    func unanswered(
        in writes: SerialCommands
    ) -> Task<CommitAnswer, Never>? {
        guard waiting > 0 else { return nil }
        let refusedBefore = refused
        return writes.enqueue(counting: nil) { [self] in
            refused == refusedBefore ? .stored : .notStored
        }
    }
}
