import BaeKit
import BaeKitServices
import BaeKitStore
import MacServices
import os.log

private let logger = Logger.bae("PressingListRows")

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
/// its entry and what its fields keep. A removal takes out its own row, this
/// view's or another write's, so a field's kept text stays with its entry.
///
/// A field sends its text after a pause, from the view that was drawn as the
/// person typed, so each change to the list reads it from here as it is when it
/// is sent.
///
/// Each change takes its turn in the queue of the pressing's writes as the
/// person makes it, so that the lists go to core one at a time. A list is made
/// at its turn from the entries the pressing has then, so it keeps what core
/// stored and what another write changed while it waited.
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

    /// A list with a change made to it.
    private struct Changed {
        var list: [Listed]
        var change = Rows.kept
    }

    /// What a change does to the rows of a list.
    private enum Rows {
        /// The list has the same rows, as after a field's edit.
        case kept
        /// The list has a row more, with this id.
        case added(Int)
        /// The list has a row less, the one with this id.
        case removed(Int)
    }

    /// Whether two values are of one entry, wherever it stands in the list.
    private let isSameEntry: (Entry, Entry) -> Bool
    /// What is sent for a row: its entry with the text its fields keep.
    private let shown: @MainActor (Row) -> Sent
    private let makeFields: () -> Fields
    private var rows: [Row] = []
    private var nextId = 0
    /// How many lists core has yet to answer, the ones that wait their turn
    /// included.
    private var unanswered = 0
    /// How many lists core has refused.
    private var refused = 0
    /// The row whose removal core has yet to answer.
    private var leaving: Int?
    /// The rows whose removal core stored.
    private var removedRows: Set<Int> = []
    /// The ids of the added entries that have no row yet, in the order of the
    /// adds.
    private var arriving: [Int] = []
    /// The last list core stored while a later one waits for its answer, for
    /// the later one to be made from when nothing reads the pressing any more,
    /// as after the person selects another folder to import.
    private var storedUnread: [Listed]?

    /// `key` is what tells one entry of the list from another; `shown` reads
    /// what is sent for a row; `makeFields` makes what a new row's fields keep.
    init(
        key: KeyPath<Entry, some Equatable>,
        shown: @escaping @MainActor (Row) -> Sent,
        makeFields: @escaping () -> Fields
    ) {
        isSameEntry = { $0[keyPath: key] == $1[keyPath: key] }
        self.shown = shown
        self.makeFields = makeFields
    }

    /// The rows of `entries`. When the list lost an entry to this view's
    /// removal, its row goes, and otherwise the row of the first entry that
    /// left; each new entry gets a row after the others.
    func showing(_ entries: [Entry]) -> [Row] {
        while rows.count > entries.count {
            let removing = leaving.flatMap { id in
                rows.firstIndex { $0.id == id }
            }
            let kept = zip(rows, entries)
                .prefix { isSameEntry($0.entry, $1) }
                .count
            rows.remove(at: removing ?? kept)
        }
        for (position, entry) in entries.enumerated() {
            if position < rows.count {
                rows[position].entry = entry
            }
            else {
                let id = arriving.isEmpty ? newId() : arriving.removeFirst()
                rows.append(Row(id: id, entry: entry, fields: makeFields()))
            }
        }
        return rows
    }

    /// Sends a list with `change` made to it through `write`, in a turn of
    /// `writer`'s list writes taken now, which `write` runs in. The list has
    /// the rows of the `entries` of `writer`'s pressing at that turn, each as
    /// `shown` reads its row then. When nothing reads the pressing any more,
    /// the list has the last one core stored while it waited, or else the
    /// rows as they are now.
    ///
    /// An edit of a row that another write removed sends nothing, tells the
    /// person through `writer` and answers `notStored`.
    func send(
        _ change: PressingListChange<Sent>,
        through writer: ReleaseFieldWriter,
        counting unansweredCount: UnansweredCount?,
        entries: KeyPath<BridgeRawPressingEdit, [Entry]> & Sendable,
        write: @escaping @MainActor ([Sent]) async -> CommitAnswer
    ) async -> CommitAnswer {
        let drawn = listed(rows)
        unanswered += 1
        let list = writer.listWrites.enqueue(
            counting: unansweredCount,
            refusal: CommitAnswer.notStored
        ) { [self] in
            defer {
                unanswered -= 1
                if unanswered == 0 {
                    storedUnread = nil
                    arriving = []
                }
            }
            let current =
                if let pressing = writer.pressing() {
                    listed(showing(pressing[keyPath: entries]))
                }
                else { listed(after: drawn) }
            guard let next = making(change, to: current) else {
                writer.listNotSent(Self.rowRemoved)
                return CommitAnswer.notStored
            }
            if case .removed(let id) = next.change {
                leaving = id
            }
            let answer = await write(next.list.map(\.sent))
            leaving = nil
            if answer == .stored {
                storedUnread = next.list
                if case .removed(let removed) = next.change {
                    removedRows.insert(removed)
                    // Core's new values have reached the app, but its view may
                    // not have drawn them yet, and `leaving` no longer names
                    // the row.
                    rows.removeAll { $0.id == removed }
                }
            }
            else {
                // A list that later text replaced is cancelled: the later
                // list carries its text, and core refused nothing the person
                // still asks for.
                if !Task.isCancelled {
                    refused += 1
                }
                if case .added(let added) = next.change {
                    arriving.removeAll { $0 == added }
                }
            }
            return answer
        }
        return await withTaskCancellationHandler {
            await list.value
        } onCancel: {
            list.cancel()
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

    /// `current` with `change` made to it; nil for an edit of a row that
    /// another write removed.
    private func making(
        _ change: PressingListChange<Sent>,
        to current: [Listed]
    ) -> Changed? {
        var next = Changed(list: current)
        switch change {
        case .edit(let id, let edit):
            if let position = next.list.firstIndex(where: { $0.id == id }) {
                edit(&next.list[position].sent)
            }
            // The person's own removal of the row takes its text with it.
            else if !removedRows.contains(id) {
                logger.warning(
                    "another write removed row \(id), whose text is not stored"
                )
                return nil
            }
        case .add(let entry):
            let id = newId()
            next.list.append(Listed(id: id, sent: entry))
            arriving.append(id)
            next.change = .added(id)
        case .remove(let id):
            next.list.removeAll { $0.id == id }
            next.change = .removed(id)
        }
        return next
    }

    /// `rows`, each as it is sent now.
    private func listed(_ rows: [Row]) -> [Listed] {
        rows.map { Listed(id: $0.id, sent: shown($0)) }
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

    /// The entries core has, when nothing reads them, for a list whose rows
    /// read `drawn` when it was asked for.
    private func listed(after drawn: [Listed]) -> [Listed] {
        guard let storedUnread else { return drawn }
        let texts = Dictionary(
            uniqueKeysWithValues: drawn.map { ($0.id, $0.sent) }
        )
        return storedUnread.map {
            Listed(id: $0.id, sent: texts[$0.id] ?? $0.sent)
        }
    }

    private func newId() -> Int {
        defer { nextId += 1 }
        return nextId
    }
}
