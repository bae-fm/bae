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
    /// The row whose removal is on its way to the form.
    private var leaving: Int?

    func remove(_ id: Int) {
        leaving = id
    }

    /// The rows of a list of `count` entries. When the list lost one entry to
    /// a removal, its row goes, and otherwise the last rows go; each new entry
    /// gets the fields `make` makes. The same `count` again changes nothing.
    func showing(_ count: Int, make: () -> Fields) -> [Row] {
        if count + 1 == rows.count,
            let position = rows.firstIndex(where: { $0.id == leaving })
        {
            rows.remove(at: position)
            leaving = nil
        }
        if rows.count > count {
            rows.removeLast(rows.count - count)
        }
        while rows.count < count {
            rows.append(Row(id: nextId, fields: make()))
            nextId += 1
        }
        return rows
    }
}
