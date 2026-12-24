import MacServices

/// The rows of one list of the pressing, its labels or its barcodes, each with
/// its entry and what its fields keep. A removal takes out its own row, so a
/// field's kept text stays with its entry. The Windows and Linux app keys its
/// rows the same way.
///
/// A field sends its text after a pause, from the view that was drawn as the
/// person typed, so each change to the list reads it from here as it is when it
/// is sent.
@MainActor
final class PressingListRows<Entry, Fields> {
    struct Row: Identifiable {
        let id: Int
        fileprivate(set) var entry: Entry
        let fields: Fields
    }

    private var rows: [Row] = []
    private var nextId = 0
    /// The rows whose removal core has yet to answer, in the order the person
    /// removed them, which is the order the list loses them.
    private var leaving: [Int] = []

    /// The rows of `entries`. When the list lost an entry to a removal, its
    /// row goes, and otherwise the last rows go; each new entry gets the fields
    /// `make` makes.
    func showing(_ entries: [Entry], make: () -> Fields) -> [Row] {
        while rows.count > entries.count {
            let position = leaving.lazy
                .compactMap { id in self.rows.firstIndex { $0.id == id } }
                .first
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

    /// The list to send, without the rows being removed: each row as `shown`
    /// reads it, and `edit` made to the row `id` while the list has it.
    func sending<Sent>(
        editing id: Int?,
        _ edit: (inout Sent) -> Void,
        shown: (Row) -> Sent
    ) -> [Sent] {
        rows.filter { !leaving.contains($0.id) }
            .map { row in
                var sent = shown(row)
                if row.id == id { edit(&sent) }
                return sent
            }
    }

    /// The person removed the row `id`, and core has yet to answer.
    func removing(_ id: Int) {
        leaving.append(id)
    }

    /// Core answered the removal of the row `id`: the row goes once core
    /// stored the list without it, and otherwise stays.
    func answeredRemoval(of id: Int, _ answer: CommitAnswer) {
        leaving.removeAll { $0 == id }
        if answer == .stored { rows.removeAll { $0.id == id } }
    }
}
