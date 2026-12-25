import BaeKitServices
import BaeKitStore
import MacServices

/// The one change a list of the pressing makes to its rows.
enum PressingListChange<Sent> {
    /// Changes what is sent for the row with this id, as a field's text does.
    case edit(Int, (inout Sent) -> Void)
    /// Puts an entry after the rows.
    case add(Sent)
    /// Leaves out the row with this id, which goes once core stored the list.
    case remove(Int)
}

/// The rows of one list of the pressing, its labels or its barcodes, each with
/// its entry and what its fields keep. A removal takes out its own row, so a
/// field's kept text stays with its entry. The Windows and Linux app keys its
/// rows the same way.
///
/// A field sends its text after a pause, from the view that was drawn as the
/// person typed, so each change to the list reads it from here as it is when it
/// is sent.
///
/// Each change takes its turn in the queue of the pressing's writes as the
/// person makes it, so that the lists go to core one at a time. A list that
/// waits its turn has the entries of the last one core stored, so it keeps each
/// entry an earlier list added, and each one whose removal core refused.
@MainActor
final class PressingListRows<Entry, Fields, Sent> {
    struct Row: Identifiable {
        let id: Int
        fileprivate(set) var entry: Entry
        let fields: Fields
    }

    /// One entry of a list sent to core, under its row's id.
    private struct Listed {
        let id: Int
        var sent: Sent
    }

    private var rows: [Row] = []
    private var nextId = 0
    /// How many lists core has yet to answer, the ones that wait their turn
    /// included.
    private var unanswered = 0
    /// How many lists core has refused.
    private var refused = 0
    /// The row whose removal core has yet to answer.
    private var leaving: Int?
    /// The ids of the added entries that have no row yet, in the order of the
    /// adds.
    private var arriving: [Int] = []
    /// The last list core stored while a later one waits for its answer.
    private var stored: [Listed]?

    /// The rows of `entries`. When the list lost an entry to a removal, its
    /// row goes, and otherwise the last rows go; each new entry gets the fields
    /// `make` makes.
    func showing(_ entries: [Entry], make: () -> Fields) -> [Row] {
        while rows.count > entries.count {
            let position = leaving.flatMap { id in
                rows.firstIndex { $0.id == id }
            }
            rows.remove(at: position ?? rows.count - 1)
        }
        for (position, entry) in entries.enumerated() {
            if position < rows.count {
                rows[position].entry = entry
            }
            else {
                let id = arriving.isEmpty ? newId() : arriving.removeFirst()
                rows.append(Row(id: id, entry: entry, fields: make()))
            }
        }
        return rows
    }

    /// Sends a list with `change` made to it through `write`, in a turn of
    /// `writes` taken now, which `write` runs in: the entries of the last list
    /// core
    /// stored while this one waited, or of the rows, each as `shown` reads its
    /// row now.
    func send(
        _ change: PressingListChange<Sent>,
        in writes: SerialCommands,
        counting unansweredCount: UnansweredCount?,
        shown: (Row) -> Sent,
        write: @escaping @MainActor ([Sent]) async -> CommitAnswer
    ) async -> CommitAnswer {
        let read = rows.map { Listed(id: $0.id, sent: shown($0)) }
        unanswered += 1
        let list = writes.enqueue(
            counting: unansweredCount,
            refusal: CommitAnswer.notStored
        ) { [self] in
            var next = listed(after: read)
            var added: Int?
            var removed: Int?
            switch change {
            case .edit(let id, let edit):
                if let position = next.firstIndex(where: { $0.id == id }) {
                    edit(&next[position].sent)
                }
            case .add(let entry):
                let id = newId()
                next.append(Listed(id: id, sent: entry))
                arriving.append(id)
                added = id
            case .remove(let id):
                next.removeAll { $0.id == id }
                removed = id
            }
            leaving = removed
            let answer = await write(next.map(\.sent))
            leaving = nil
            unanswered -= 1
            if answer == .stored {
                stored = next
                // Core's new values have reached the app, but its view may not
                // have drawn them yet, and `leaving` no longer names the row:
                // without this, that draw would drop the last row instead.
                rows.removeAll { $0.id == removed }
            }
            else {
                refused += 1
                arriving.removeAll { $0 == added }
            }
            if unanswered == 0 {
                stored = nil
                arriving = []
            }
            return answer
        }
        return await withTaskCancellationHandler {
            await list.value
        } onCancel: {
            list.cancel()
        }
    }

    /// Ends once core has answered each list sent so far; `nil` while none
    /// waits for an answer. It answers `notStored` when core refused one of
    /// them, so that what waits to save does not go on. `writes` is the queue
    /// the lists were sent in.
    func unansweredLists(
        in writes: SerialCommands
    ) -> Task<CommitAnswer, Never>? {
        guard unanswered > 0 else { return nil }
        let refusedBefore = refused
        return writes.enqueue(counting: nil) { [self] in
            refused == refusedBefore ? .stored : .notStored
        }
    }

    /// The entries core has for a list whose rows read `read` when it was
    /// asked for.
    private func listed(after read: [Listed]) -> [Listed] {
        guard let stored else { return read }
        let texts = Dictionary(
            uniqueKeysWithValues: read.map { ($0.id, $0.sent) }
        )
        return stored.map { Listed(id: $0.id, sent: texts[$0.id] ?? $0.sent) }
    }

    private func newId() -> Int {
        defer { nextId += 1 }
        return nextId
    }
}
