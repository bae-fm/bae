import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

/// An import list whose items a test replaces. The list's view answers the
/// rows on screen with the items around them, as core sizes a window. When
/// a test replaces the items, the list sends the new rows to every open view
/// and count.
final class MutableImportList: @unchecked Sendable {
    private final class View: @unchecked Sendable {
        let feed = ImportFeed<ListViewDelivery<BridgeImportListItem>>()
        var shown: ClosedRange<Int>
        var keepsTopRow: Bool
        var stopped = false

        init(_ rows: BridgeRowsOnScreen) {
            shown = rows.positions
            keepsTopRow = rows.keepsTopRow
        }
    }

    private let lock = NSLock()
    private var items: [BridgeImportListItem]
    private var views: [View] = []
    private var counts: [ImportFeed<LibraryListCount>] = []
    private let answered =
        Recorded<(shown: ClosedRange<Int>, start: Int)?>(nil)

    init(items: [BridgeImportListItem]) {
        self.items = items
    }

    private func delivery(
        of shown: ClosedRange<Int>,
        topRowMovedBy: Int = 0
    ) -> ListViewDelivery<BridgeImportListItem> {
        lock.withLock {
            let window = BridgeListQueries<BridgeImportListItem>
                .fixedDelivery(
                    first: shown.lowerBound,
                    last: shown.upperBound,
                    rows: items
                )
            return ListViewDelivery(
                start: window.start,
                rows: window.rows,
                topRowMovedBy: topRowMovedBy
            )
        }
    }

    /// The rows on screen a view last reported, and the first position of
    /// the window the list answered them with; nil before a view opens.
    func lastAnswer() -> (shown: ClosedRange<Int>, start: Int)? {
        answered.value
    }

    /// Answer the rows on screen `shown` that a view reported with the window
    /// around them, and record the answer as the last.
    private func answer(_ shown: ClosedRange<Int>)
        -> ListViewDelivery<BridgeImportListItem>
    {
        let window = delivery(of: shown)
        answered.change { $0 = (shown, window.start) }
        return window
    }

    /// Replace the list's items and deliver the change to everything open.
    func replaceItems(_ next: [BridgeImportListItem]) async {
        let (before, views) = lock.withLock {
            let before = items
            items = next
            return (before, self.views.filter { !$0.stopped })
        }
        for feed in lock.withLock({ counts }) {
            feed.emit(count)
        }
        for view in views {
            var movedBy = 0
            if view.keepsTopRow {
                movedBy = ListViewDelivery<BridgeImportListItem>
                    .movedTopRow(
                        at: view.shown.lowerBound,
                        from: before,
                        to: next
                    )
                view.shown =
                    (view.shown.lowerBound
                        + movedBy)...(view.shown.upperBound + movedBy)
            }
            view.feed.emit(delivery(of: view.shown, topRowMovedBy: movedBy))
        }
    }

    private var count: LibraryListCount {
        let rows = UInt64(lock.withLock { items.count })
        return LibraryListCount(
            rows: rows,
            items: rows,
            extra: .importing(
                narrowed: nil,
                tabs: BridgeTriageTabCounts(pending: 0, done: 0, skipped: 0)
            )
        )
    }

    /// A handle over this list, whose view changes open at the top, and
    /// which reveals a candidate where it sits among the items now.
    var handle: ImportListHandle {
        .stub(
            queries: { [self] _ in queries },
            revealCandidate: { [self] request, key in
                position(of: key)
                    .map { position in
                        BridgeImportListReveal.fixed(
                            from: request,
                            on: .pending,
                            at: UInt64(position)
                        )
                    }
            }
        )
    }

    /// Where the candidate `key` sits among the items now, on Found.
    private func position(of key: Data) -> Int? {
        lock.withLock {
            items.firstIndex { item in
                if case .candidate(_, let row, _) = item {
                    row.candidateKey == key
                }
                else {
                    false
                }
            }
        }
    }

    private var queries: BridgeListQueries<BridgeImportListItem> {
        BridgeListQueries(
            view: { [self] shown in
                let view = View(shown)
                lock.withLock { views.append(view) }
                view.feed.emit(answer(view.shown))
                return ListViewQuery(
                    setVisible: { [self] rows in
                        view.shown = rows.positions
                        view.keepsTopRow = rows.keepsTopRow
                        view.feed.emit(answer(view.shown))
                    },
                    values: PulledValues(
                        read: {
                            ListViewAnswer(window: try await view.feed.next())
                        },
                        cancel: { view.stopped = true }
                    )
                )
            },
            count: { [self] in
                let feed = ImportFeed<LibraryListCount>()
                lock.withLock { counts.append(feed) }
                feed.emit(count)
                return PulledValues(read: { try await feed.next() })
            }
        )
    }
}

/// One feed of values a fixture answers a read with: a test emits, the read
/// takes them in order.
final class ImportFeed<Value: Sendable>: @unchecked Sendable {
    private let stream: AsyncStream<Value>
    private let continuation: AsyncStream<Value>.Continuation
    private var iterator: AsyncStream<Value>.AsyncIterator

    init() {
        (stream, continuation) = AsyncStream.makeStream()
        iterator = stream.makeAsyncIterator()
    }

    func emit(_ value: Value) { continuation.yield(value) }

    func next() async throws -> Value {
        guard let value = await iterator.next() else {
            throw CancellationError()
        }
        return value
    }
}
