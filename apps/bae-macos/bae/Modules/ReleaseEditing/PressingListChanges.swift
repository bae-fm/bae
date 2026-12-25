import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices
import os.log

private let logger = Logger.bae("PressingListChanges")

/// What one change of a list of the pressing does to its rows.
enum PressingRowChange {
    case adds
    /// Sets a text of the row with this id.
    case edits(id: String)
    case removes(id: String)
}

extension BridgeLabelChange {
    var rowChange: PressingRowChange {
        switch self {
        case .add: .adds
        case .name(let id, _), .catalogNumber(let id, _): .edits(id: id)
        case .remove(let id): .removes(id: id)
        }
    }
}

extension BridgeBarcodeChange {
    var rowChange: PressingRowChange {
        switch self {
        case .add: .adds
        case .code(let id, _): .edits(id: id)
        case .remove(let id): .removes(id: id)
        }
    }
}

/// The changes to one list of the pressing, its labels or its barcodes, that
/// core has yet to answer.
///
/// Each change takes its turn in the queue of the pressing's writes as the
/// person makes it, so that they go to core one at a time. A change names its
/// row by the id core gave it, so it reaches that row whatever the writes
/// before it did to the list.
@MainActor
final class PressingListChanges {
    /// How many changes core has yet to answer, the ones that wait their turn
    /// included.
    private var waiting = 0
    /// How many changes core has refused, or were not sent.
    private var refused = 0
    /// The rows whose removal by this view core stored.
    private var removedRows: Set<String> = []

    /// Runs `write`, which sends the one change `rowChange` tells of, in a
    /// turn of `writer`'s list writes taken now. `rowIds` reads the ids of the
    /// list's rows at that turn, and reads nil when nothing reads the pressing
    /// any more.
    ///
    /// An edit of a row that another write removed sends nothing, tells the
    /// person through `writer` and answers `notStored`.
    func send(
        _ rowChange: PressingRowChange,
        through writer: ReleaseFieldWriter,
        counting unansweredCount: UnansweredCount?,
        rowIds: @escaping @MainActor () -> [String]?,
        write: @escaping @MainActor () async -> CommitAnswer
    ) async -> CommitAnswer {
        writer.listChanging()
        waiting += 1
        let change = writer.listWrites.enqueue(
            counting: unansweredCount,
            refusal: CommitAnswer.notStored
        ) { [self] in
            let answer: CommitAnswer
            // The person's own removal of a row takes its text with it, so
            // only another write's removal leaves text to tell of.
            if case .edits(let id) = rowChange, !removedRows.contains(id),
                let present = rowIds(), !present.contains(id)
            {
                logger.warning(
                    "another write removed row \(id), whose text is not stored"
                )
                writer.listNotSent(Self.rowRemoved)
                answer = .notStored
            }
            else {
                answer = await write()
                if answer == .stored, case .removes(let id) = rowChange {
                    removedRows.insert(id)
                }
            }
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

    /// Why text typed in a row that another write removed is not stored.
    private static var rowRemoved: DisplayError {
        DisplayError(
            line: String(
                localized:
                    "Another change removed that row, so your text was not saved."
            )
        )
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
