import BaeKit
import BaeKitStore

#if DEBUG
    import Foundation

    // Reads over fixed rows, for shots and tests: each answers every
    // request with its slice of rows given already in order, which only core
    // orders and windows in a running app. Debug builds only.

    extension PulledValues {
        /// A read that answers `value` once and then waits, for previews and
        /// tests of a live read with nothing more to say.
        public static func fixed(_ value: Value) -> PulledValues<Value> {
            let answered = FixedAnswer()
            return PulledValues(read: {
                if answered.take() { return value }
                try await Task.sleep(for: .seconds(3600))
                throw CancellationError()
            })
        }
    }

    extension PulledValues {
        /// A read that answers `value` once and then waits until it is
        /// cancelled; it counts in `answers` from its first ask until the
        /// reader asks again or cancels.
        public static func fixed(_ value: Value, answers: UnansweredCount)
            -> PulledValues<Value>
        {
            let requests = FixedRequests<Void>(answers: answers)
            requests.request(())
            return PulledValues(
                read: {
                    try await requests.take()
                    return value
                },
                cancel: { requests.close() }
            )
        }
    }

    private final class FixedAnswer: @unchecked Sendable {
        private let lock = NSLock()
        private var answered = false

        /// True the first time it is asked.
        func take() -> Bool {
            lock.withLock {
                defer { answered = true }
                return !answered
            }
        }
    }

    extension KeyedDetailQuery {
        /// A read over fixed details, for shots and tests: every id is
        /// answered with what `lookup` finds for it.
        public static func fixed(
            answers: UnansweredCount,
            _ lookup: @escaping @Sendable (Id) -> Value?
        ) -> KeyedDetailQuery<Value, Id> {
            let requests = FixedRequests<Id>(answers: answers)
            return KeyedDetailQuery(
                setId: { requests.request($0) },
                values: PulledValues(
                    read: {
                        let id = try await requests.take()
                        return KeyedDetailDelivery(id: id, value: lookup(id))
                    },
                    cancel: { requests.close() }
                )
            )
        }
    }

    /// The requests a fixed query answers: the latest one not yet answered,
    /// handed to the one reader waiting for it. A request counts in `answers`
    /// from when it is made until its reader asks for the next one, or the
    /// query closes; one replacing a request no reader has taken yet is the
    /// same read asked again.
    final class FixedRequests<Request: Sendable>: @unchecked Sendable {
        private let answers: UnansweredCount
        private let lock = NSLock()
        private var pending: Request?
        private var waiter: CheckedContinuation<Request, any Error>?
        /// A request handed to the reader whose answer it has not taken up.
        private var handedOut = false
        private var closed = false

        init(answers: UnansweredCount) {
            self.answers = answers
        }

        func request(_ request: Request) {
            let (waiter, asked):
                (CheckedContinuation<Request, any Error>?, Int) =
                    lock.withLock {
                        // A closed query answers nothing more.
                        if closed { return (nil, 0) }
                        if let waiter = self.waiter {
                            self.waiter = nil
                            handedOut = true
                            return (waiter, 1)
                        }
                        let asked = pending == nil ? 1 : 0
                        pending = request
                        return (nil, asked)
                    }
            answers.change(by: asked)
            waiter?.resume(returning: request)
        }

        /// The next request, once there is one. Asking again means the
        /// reader took up the answer to the last.
        func take() async throws -> Request {
            let answered = lock.withLock {
                defer { handedOut = false }
                return handedOut ? 1 : 0
            }
            answers.change(by: -answered)
            return try await withCheckedThrowingContinuation { continuation in
                let result: Result<Request, any Error>? = lock.withLock {
                    if closed { return .failure(CancellationError()) }
                    if let pending {
                        self.pending = nil
                        handedOut = true
                        return .success(pending)
                    }
                    waiter = continuation
                    return nil
                }
                if let result { continuation.resume(with: result) }
            }
        }

        func close() {
            let (waiter, open):
                (CheckedContinuation<Request, any Error>?, Int) =
                    lock.withLock {
                        closed = true
                        let waiter = self.waiter
                        self.waiter = nil
                        let open =
                            (handedOut ? 1 : 0) + (pending == nil ? 0 : 1)
                        handedOut = false
                        pending = nil
                        return (waiter, open)
                    }
            answers.change(by: -open)
            waiter?.resume(throwing: CancellationError())
        }
    }

    extension StorageSelectionQuery {
        /// A selection read whose answers the caller chose, in core's place,
        /// for shots and tests: the fixture answers each set of ids with what
        /// `answer` returns for it.
        public static func fixed(
            answers: UnansweredCount,
            _ answer:
                @escaping @Sendable (Set<String>) -> BridgeStorageSelection
        ) -> StorageSelectionQuery {
            let requests = FixedRequests<[String]>(answers: answers)
            requests.request([])
            return StorageSelectionQuery(
                setSelected: { requests.request($0) },
                values: PulledValues(
                    read: { answer(Set(try await requests.take())) },
                    cancel: { requests.close() }
                )
            )
        }
    }

    /// The window core asks for around the rows from `first` to `last` on
    /// screen: those rows and a screen of rows on each side.
    public struct FixedWindow: Equatable, Sendable {
        /// The position of the window's first row.
        public let start: Int
        /// How many rows the window asks for.
        public let limit: Int

        public init(first: Int, last: Int) {
            let screen = last - first + 1
            start = max(0, first - screen)
            limit = 3 * screen
        }
    }

    extension BridgeListQueries {
        /// The delivery a fixed list's view answers the rows from `first` to
        /// `last` on screen with: the rows of their `FixedWindow`, where the
        /// rows arrive in order.
        public static func fixedDelivery(
            first: Int,
            last: Int,
            rows: [Row]
        ) -> ListViewDelivery<Row> {
            let window = FixedWindow(first: first, last: last)
            let start = min(window.start, rows.count)
            let end = min(start + window.limit, rows.count)
            return ListViewDelivery(
                start: start,
                rows: start < end ? Array(rows[start..<end]) : []
            )
        }

        /// The view read of a fixed list: each report of the rows on screen
        /// or of the detail cards counts in `answers` until the fixed list
        /// answers it with its rows around those on screen, with the cards'
        /// rows marked.
        private static func fixedView(
            of rows: [Row],
            answers: UnansweredCount,
            sections: [BridgeLibraryBrowseSection]
        ) -> @Sendable (UInt64, UInt64) -> ListViewQuery<Row>
        where Row: Identifiable {
            { first, last in
                let requests = FixedRequests<FixedViewRequest>(
                    answers: answers
                )
                let asked = FixedViewAsked(
                    FixedViewRequest(shown: Int(first)...Int(last), cards: [])
                )
                requests.request(asked.change { _ in })
                let values = PulledValues<ListViewDelivery<Row>>(
                    read: {
                        let request = try await requests.take()
                        let delivery = Self.fixedDelivery(
                            first: request.shown.lowerBound,
                            last: request.shown.upperBound,
                            rows: rows
                        )
                        return ListViewDelivery(
                            start: delivery.start,
                            rows: delivery.rows,
                            detailRows: Self.detailRows(
                                for: request.cards,
                                in: delivery,
                                sections: sections
                            )
                        )
                    },
                    cancel: { requests.close() }
                )
                return ListViewQuery(
                    setVisible: { first, last in
                        requests.request(
                            asked.change { $0.shown = Int(first)...Int(last) }
                        )
                    },
                    setDetailCards: { cards in
                        requests.request(asked.change { $0.cards = cards })
                    },
                    values: values
                )
            }
        }

        /// What a fixed list's view was last asked for.
        private struct FixedViewRequest: Sendable {
            var shown: ClosedRange<Int>
            var cards: [BridgeAlbumCard]
        }

        /// The last request of a fixed list's view, which each call to the
        /// view changes a part of.
        private final class FixedViewAsked: @unchecked Sendable {
            private let lock = NSLock()
            private var request: FixedViewRequest

            init(_ request: FixedViewRequest) {
                self.request = request
            }

            /// The request as `change` leaves it.
            func change(_ change: (inout FixedViewRequest) -> Void)
                -> FixedViewRequest
            {
                lock.withLock {
                    change(&request)
                    return request
                }
            }
        }

        /// Which of the rows of `window` each of `cards` is, as core's album
        /// window marks them: with `sections`, the card's album in its
        /// artist's section, and without, the album of a card with no
        /// section.
        public static func detailRows(
            for cards: [BridgeAlbumCard],
            in window: ListViewDelivery<Row>,
            sections: [BridgeLibraryBrowseSection]
        ) -> [BridgeAlbumDetailRow]
        where Row: Identifiable {
            cards.map { card in
                var positions: Range<Int>?
                if sections.isEmpty {
                    if card.sectionId == nil {
                        positions = 0..<Int.max
                    }
                }
                else if let section = sections.first(
                    where: { $0.id == card.sectionId }
                ) {
                    let first = Int(section.firstPosition)
                    positions = first..<(first + Int(section.albumCount))
                }
                let row = window.rows.indices.first {
                    positions?.contains(window.start + $0) == true
                        && AnyHashable(window.rows[$0].id)
                            == AnyHashable(card.albumId)
                }
                return BridgeAlbumDetailRow(
                    card: card,
                    row: row.map(UInt64.init)
                )
            }
        }

        /// A list over fixed, already-sorted rows, for shots and tests: the
        /// list's view answers the rows on screen with its rows around them.
        /// Each report of the rows on screen counts in `answers` until the
        /// list answers it.
        public static func fixed(
            _ rows: [Row],
            answers: UnansweredCount,
            sections: [BridgeLibraryBrowseSection] = [],
            extra: LibraryListCount.Extra = .library(.none)
        ) -> BridgeListQueries<Row>
        where Row: Identifiable {
            let view = Self.fixedView(
                of: rows,
                answers: answers,
                sections: sections
            )
            let count: @Sendable () -> PulledValues<LibraryListCount> = {
                let value = LibraryListCount(
                    rows: UInt64(rows.count),
                    items: UInt64(rows.count),
                    extra: extra
                )
                return PulledValues<LibraryListCount>.fixed(value)
            }
            var headings:
                (@Sendable () -> PulledValues<[BridgeLibraryBrowseSection]>)?
            if !sections.isEmpty {
                headings = {
                    PulledValues<[BridgeLibraryBrowseSection]>.fixed(sections)
                }
            }
            return BridgeListQueries<Row>(
                view: view,
                count: count,
                sections: headings
            )
        }

        /// A list of `rows` whose first view read answers only the first
        /// `readable` of them and whose next fails with `error`, for shots
        /// and tests of the screen that shows a list bae failed to read to
        /// its end.
        public static func failing(
            _ error: any Error & Sendable,
            after readable: Int,
            of rows: [Row],
            answers: UnansweredCount
        ) -> BridgeListQueries<Row>
        where Row: Identifiable {
            let fixed = BridgeListQueries<Row>.fixed(rows, answers: answers)
            return BridgeListQueries<Row>(
                view: { first, last -> ListViewQuery<Row> in
                    let readRows = ListViewDelivery(
                        start: 0,
                        rows: Array(rows.prefix(readable))
                    )
                    let asked = Int(first)...Int(last)
                    let requests = FixedRequests<ClosedRange<Int>>(
                        answers: answers
                    )
                    requests.request(asked)
                    let answered = FixedAnswer()
                    return ListViewQuery(
                        setVisible: { _, _ in },
                        values: PulledValues<ListViewDelivery<Row>>(
                            read: {
                                _ = try await requests.take()
                                guard answered.take() else { throw error }
                                // The failure follows the rows with no new
                                // report of the rows on screen.
                                requests.request(asked)
                                return readRows
                            },
                            cancel: { requests.close() }
                        )
                    )
                },
                count: fixed.count
            )
        }

        /// A list whose every view read fails with `error`, for shots and
        /// tests of the screen that shows a list bae failed to read.
        public static func failing(
            _ error: any Error & Sendable,
            answers: UnansweredCount
        ) -> BridgeListQueries<Row>
        where Row: Identifiable {
            let empty = BridgeListQueries<Row>.fixed([], answers: answers)
            return BridgeListQueries<Row>(
                view: { first, last -> ListViewQuery<Row> in
                    let requests = FixedRequests<ClosedRange<Int>>(
                        answers: answers
                    )
                    requests.request(Int(first)...Int(last))
                    return ListViewQuery(
                        setVisible: { requests.request(Int($0)...Int($1)) },
                        values: PulledValues<ListViewDelivery<Row>>(
                            read: {
                                _ = try await requests.take()
                                throw error
                            },
                            cancel: { requests.close() }
                        )
                    )
                },
                count: empty.count
            )
        }
    }

    #if os(macOS)
        extension ImportListHandle {
            /// An import list over fixed, already-ordered `items`, for shots and
            /// tests, on `tab`: the list's view answers the rows on screen with
            /// the items around them under every request, a view or fold opens
            /// at the top and hides nothing, and the list finds a candidate at
            /// its place in `items`.
            public static func fixed(
                items: [BridgeImportListItem],
                tab: BridgeTriageTab,
                extra: LibraryListCount.Extra = .importing(
                    narrowed: nil,
                    tabs: BridgeTriageTabCounts(pending: 0, done: 0, skipped: 0)
                )
            ) -> ImportListHandle {
                let queries = BridgeListQueries<BridgeImportListItem>
                    .fixed(
                        items,
                        answers: UnansweredCount(),
                        extra: extra
                    )
                return ImportListHandle(
                    queries: { _ in queries },
                    summary: {
                        PulledValues<BridgeImportQueueSummary>
                            .fixed(
                                BridgeImportQueueSummary(
                                    hasWatchedFolders: false,
                                    hasGroups: false
                                )
                            )
                    },
                    filterEntries: {
                        PulledValues<[BridgePendingFilterEntry]>.fixed([])
                    },
                    selection: {
                        ImportSelectionQuery(
                            setSelected: { _ in },
                            values: PulledValues<BridgeSelectionSummary>
                                .fixed(
                                    BridgeSelectionSummary(
                                        count: 0,
                                        single: nil,
                                        offers: []
                                    )
                                )
                        )
                    },
                    viewChange: { _, _, _ in
                        BridgeImportListViewChange(opening: .top, left: [])
                    },
                    revealCandidate: { request, key in
                        position(of: key, in: items)
                            .map { position in
                                BridgeImportListReveal.fixed(
                                    from: request,
                                    on: tab,
                                    at: UInt64(position)
                                )
                            }
                    },
                    candidatePosition: { _, key in
                        position(of: key, in: items).map(UInt64.init)
                    },
                    firstIdentifyingCandidate: { _ in nil }
                )
            }

            /// Where the candidate `key` sits in the fixed `items`.
            public static func position(
                of key: Data,
                in items: [BridgeImportListItem]
            ) -> Int? {
                items.firstIndex { item in
                    switch item {
                    case .candidate(_, let row, _):
                        row.candidateKey == key
                    case .invalid(_, let invalid):
                        invalid.candidateKey == key
                    case .groupHeader:
                        false
                    }
                }
            }
        }

        extension BridgeImportListReveal {
            /// What core answers when asked to reveal a candidate that sits in no
            /// group from `request`: the request on `tab` with the text and
            /// Found's filter cleared, and the candidate at `position`. A fixed
            /// list or a test stands in for core with it.
            public static func fixed(
                from request: BridgeImportListRequest,
                on tab: BridgeTriageTab,
                at position: UInt64
            ) -> BridgeImportListReveal {
                var revealed = request
                revealed.view.tab = tab
                revealed.view.filterText = ""
                revealed.view.pendingFilter = .all
                return BridgeImportListReveal(
                    request: revealed,
                    position: position
                )
            }
        }
    #endif

    extension AlbumList {
        /// A pre-populated list for shots and tests, seeded with
        /// `albums` so the view renders without waiting for an async
        /// round-trip.
        ///
        /// Rows render in the order given. The live grid is ordered by the database,
        /// through the `ORDER BY` its window queries build; a shot holds a hand-written
        /// list with no database, so it presents the order its author wrote.
        public static func preview(albums: [BridgeAlbum]) -> AlbumList {
            let rows = albums.map {
                BridgeAlbumAppearance(
                    album: $0,
                    primaryReleaseUnplayable: false,
                    displayArtistLine: $0.artistLine
                )
            }
            let extra = LibraryListCount.Extra.albums(
                .albumGrid(
                    canShuffle: true,
                    grouped: false,
                    everyCardShowsArtistLine: true
                )
            )
            let list = AlbumList(
                queries: .fixed(rows, answers: UnansweredCount(), extra: extra),
                onError: { _ in },
            )
            list.preloadRows(rows: rows, extra: extra)
            return list
        }
    }

    extension ReleaseFilesQuery {
        /// A read over fixed files, for shots and tests: every request is
        /// answered with `files` as given, whatever order it asks for.
        public static func fixed(
            _ files: [BridgeFile],
            answers: UnansweredCount
        ) -> ReleaseFilesQuery {
            let requests = FixedRequests<BridgeReleaseFilesRequest?>(
                answers: answers
            )
            return ReleaseFilesQuery(
                setRequest: { requests.request($0) },
                values: PulledValues(
                    read: {
                        BridgeReleaseFilesSnapshot(
                            request: try await requests.take(),
                            files: files
                        )
                    },
                    cancel: { requests.close() }
                )
            )
        }
    }
#endif
