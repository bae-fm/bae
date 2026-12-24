import BaeKit
import BaeKitStore

#if DEBUG
    // Reads over fixed rows, for shots and tests: each answers every
    // request with its slice of rows given already in order, which only core
    // orders and windows in a running app. Debug builds only.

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

    extension ListViewDelivery {
        /// The artists' groups `rows` are in, as core's album window names
        /// them: each of `sections` that has one of those rows.
        public func groups(
            among sections: [BridgeLibraryBrowseSection]
        ) -> [BridgeAlbumGridWindowGroup] {
            let positions = start..<end
            return
                sections.filter { section in
                    let first = Int(section.firstPosition)
                    return positions.overlaps(
                        first..<(first + Int(section.albumCount))
                    )
                }
                .map {
                    BridgeAlbumGridWindowGroup(
                        sectionId: $0.id,
                        firstPosition: $0.firstPosition
                    )
                }
        }
    }

    extension BridgeListQueries {
        /// The delivery a fixed list's view answers the rows from `first` to
        /// `last` on screen with: the rows of their `FixedWindow`, where the
        /// rows arrive in order. It names the groups those rows are in among
        /// `sections`, and says nothing of groups when `sections` is nil.
        public static func fixedDelivery(
            first: Int,
            last: Int,
            rows: [Row],
            sections: [BridgeLibraryBrowseSection]?
        ) -> ListViewDelivery<Row> {
            let window = FixedWindow(first: first, last: last)
            let start = min(window.start, rows.count)
            let end = min(start + window.limit, rows.count)
            let delivery = ListViewDelivery(
                start: start,
                rows: start < end ? Array(rows[start..<end]) : [],
                groups: nil
            )
            guard let sections else { return delivery }
            return ListViewDelivery(
                start: delivery.start,
                rows: delivery.rows,
                groups: delivery.groups(among: sections)
            )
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
        ) -> BridgeListQueries<Row> {
            let view: @Sendable (UInt64, UInt64) -> ListViewQuery<Row> = {
                first,
                last in
                let requests = FixedRequests<ClosedRange<Int>>(
                    answers: answers
                )
                requests.request(Int(first)...Int(last))
                return ListViewQuery(
                    setVisible: { requests.request(Int($0)...Int($1)) },
                    values: PulledValues<ListViewAnswer<Row>>(
                        read: {
                            let shown = try await requests.take()
                            return ListViewAnswer(
                                window: Self.fixedDelivery(
                                    first: shown.lowerBound,
                                    last: shown.upperBound,
                                    rows: rows,
                                    sections: sections
                                )
                            )
                        },
                        cancel: { requests.close() }
                    )
                )
            }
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
        ) -> BridgeListQueries<Row> {
            let fixed = BridgeListQueries<Row>.fixed(rows, answers: answers)
            return BridgeListQueries<Row>(
                view: { first, last -> ListViewQuery<Row> in
                    let readRows = ListViewAnswer(
                        window: ListViewDelivery(
                            start: 0,
                            rows: Array(rows.prefix(readable)),
                            groups: nil
                        )
                    )
                    let asked = Int(first)...Int(last)
                    let requests = FixedRequests<ClosedRange<Int>>(
                        answers: answers
                    )
                    requests.request(asked)
                    let answered = FixedAnswer()
                    return ListViewQuery(
                        setVisible: { _, _ in },
                        values: PulledValues<ListViewAnswer<Row>>(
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
        ) -> BridgeListQueries<Row> {
            let empty = BridgeListQueries<Row>.fixed([], answers: answers)
            return BridgeListQueries<Row>(
                view: { first, last -> ListViewQuery<Row> in
                    let requests = FixedRequests<ClosedRange<Int>>(
                        answers: answers
                    )
                    requests.request(Int(first)...Int(last))
                    return ListViewQuery(
                        setVisible: { requests.request(Int($0)...Int($1)) },
                        values: PulledValues<ListViewAnswer<Row>>(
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
#endif
