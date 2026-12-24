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
/// The lists go to core one at a time: which rows a list leaves out is settled
/// once core has answered the list before it, so that no list leaves out a row
/// whose removal core refused.
@MainActor
final class PressingListRows<Entry, Fields> {
    struct Row: Identifiable {
        let id: Int
        fileprivate(set) var entry: Entry
        let fields: Fields
    }

    private var rows: [Row] = []
    private var nextId = 0
    private let lists = SerialCommands()
    /// How many lists core has yet to answer, the ones that wait their turn
    /// included.
    private var unanswered = 0
    /// The row whose removal core has yet to answer.
    private var leaving: Int?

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
                rows.append(Row(id: nextId, entry: entry, fields: make()))
                nextId += 1
            }
        }
        return rows
    }

    /// Sends the list of the rows with `change` made to it through `write`,
    /// once core has answered each list sent before it: each row as `shown`
    /// reads it now, without the rows that went while the list waited.
    func send<Sent>(
        _ change: PressingListChange<Sent>,
        counting unansweredCount: UnansweredCount?,
        shown: (Row) -> Sent,
        write: @escaping @MainActor ([Sent]) async -> CommitAnswer
    ) async -> CommitAnswer {
        let read = rows.map { row in
            var sent = shown(row)
            if case .edit(let id, let edit) = change, row.id == id {
                edit(&sent)
            }
            return (id: row.id, sent: sent)
        }
        let removed: Int? =
            if case .remove(let id) = change { id }
            else { nil }
        let added: [Sent] =
            if case .add(let entry) = change { [entry] }
            else { [] }
        unanswered += 1
        let list = lists.enqueue(counting: unansweredCount) { [self] in
            let kept = read.filter { entry in
                entry.id != removed && rows.contains { $0.id == entry.id }
            }
            leaving = removed
            let answer = await write(kept.map(\.sent) + added)
            leaving = nil
            if answer == .stored { rows.removeAll { $0.id == removed } }
            unanswered -= 1
            return answer
        }
        return await withTaskCancellationHandler {
            await list.value
        } onCancel: {
            list.cancel()
        }
    }

    /// Ends once core has answered each list sent so far; `nil` while none
    /// waits for an answer. Its answer is `stored`: a list that core refused
    /// has said why.
    func unansweredLists() -> Task<CommitAnswer, Never>? {
        guard unanswered > 0 else { return nil }
        return lists.enqueue(counting: nil) { .stored }
    }
}
