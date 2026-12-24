import MacServices

/// The rows of one list of the pressing, its labels or its barcodes, each with
/// what its fields keep. A removal takes out its own row, so a field's kept
/// text stays with its entry. The Windows and Linux app keys its rows the same
/// way.
@MainActor
final class PressingListRows<Fields> {
    struct Row: Identifiable {
        let id: Int
        let fields: Fields
    }

    private var rows: [Row] = []
    private var nextId = 0
    /// The rows whose removal core has yet to answer, in the order the person
    /// removed them, which is the order the list loses them.
    private var leaving: [Int] = []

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

    /// The rows of a list of `count` entries. When the list lost one entry to
    /// a removal, its row goes, and otherwise the last rows go; each new entry
    /// gets the fields `make` makes. The same `count` again changes nothing.
    func showing(_ count: Int, make: () -> Fields) -> [Row] {
        while rows.count > count {
            let position = leaving.lazy
                .compactMap { id in self.rows.firstIndex { $0.id == id } }
                .first
            rows.remove(at: position ?? rows.count - 1)
        }
        while rows.count < count {
            rows.append(Row(id: nextId, fields: make()))
            nextId += 1
        }
        return rows
    }
}
