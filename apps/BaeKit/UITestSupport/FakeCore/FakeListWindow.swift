#if DEBUG
    import BaeKit
    import BaeKitServices

    extension BridgeRowsOnScreen {
        /// The rows as a fake core records them in its calls.
        var recorded: String {
            "\(first), \(last)" + (keepsTopRow ? ", keeps" : "")
        }

        /// The rows that end a call's record, after what else the call names,
        /// such as its list. Nil when the record ends with no rows.
        public init?(recorded call: String) {
            var parts = call.components(separatedBy: ", ")[...]
            let keeps = parts.last == "keeps"
            if keeps { parts = parts.dropLast() }
            let ends = parts.suffix(2).compactMap { UInt64($0) }
            guard ends.count == 2 else { return nil }
            self.init(first: ends[0], last: ends[1], keepsTopRow: keeps)
        }
    }

    /// The window a fake list view delivers around the rows on screen, by
    /// core's rule for a list's window. The window has the rows on screen and
    /// a screen of rows on each side. A new window is due once the rows on
    /// screen come within half a screen of an edge past which the list goes
    /// on, or once the screen shows more rows than the window was sized for.
    /// A view that doesn't page delivers the whole list, so no report of the
    /// rows on screen makes a new window due.
    struct FakeListWindow {
        private let pages: Bool
        private var shown: ClosedRange<Int>
        /// Whether the screen keeps its top row, as it last reported.
        private var keepsTopRow: Bool
        /// How far the rows on screen moved with that row since the last
        /// window.
        private var topRowMovedBy = 0
        /// The last window delivered.
        private var delivered: Delivered?

        private struct Delivered {
            /// The position of the window's first row.
            let start: Int
            /// How many rows the window asked for.
            let limit: Int
            /// How many rows the window got.
            let count: Int
        }

        init(pages: Bool, shown: BridgeRowsOnScreen) {
            self.pages = pages
            self.shown = shown.positions
            keepsTopRow = shown.keepsTopRow
        }

        /// The screen shows `rows` now. Answers whether a new window is due
        /// for them.
        mutating func show(_ rows: BridgeRowsOnScreen) -> Bool {
            shown = rows.positions
            keepsTopRow = rows.keepsTopRow
            guard pages, let delivered else { return false }
            let wanted = wanted
            let near = (shown.count + 1) / 2
            let outgrown = delivered.limit < wanted.limit
            let nearTop =
                delivered.start > 0
                && shown.lowerBound < delivered.start + near
            let nearEnd =
                delivered.count == delivered.limit
                && shown.upperBound + near >= delivered.start + delivered.count
            guard outgrown || nearTop || nearEnd else { return false }
            // A window equal to the last one is not delivered again.
            return (wanted.start, wanted.limit)
                != (delivered.start, delivered.limit)
        }

        /// Move the rows on screen with the row that the screen keeps on top,
        /// as core does when the list's rows change from `before` to `rows`.
        mutating func follow<Row: Identifiable & Sendable>(
            from before: [Row],
            to rows: [Row]
        ) {
            guard keepsTopRow else { return }
            let movedBy = ListViewDelivery.movedTopRow(
                at: shown.lowerBound,
                from: before,
                to: rows
            )
            shown =
                (shown.lowerBound + movedBy)...(shown.upperBound + movedBy)
            topRowMovedBy += movedBy
        }

        /// How far the next window says core moved the top row. The window
        /// after it says how far core moved the row since.
        mutating func takeTopRowMovedBy() -> Int {
            defer { topRowMovedBy = 0 }
            return topRowMovedBy
        }

        /// The window of the rows on screen.
        private var wanted: FixedWindow {
            FixedWindow(first: shown.lowerBound, last: shown.upperBound)
        }

        /// The window around the rows on screen, of `rows` in list order.
        mutating func delivery<Row: Sendable>(of rows: [Row])
            -> ListViewDelivery<Row>
        {
            let movedBy = takeTopRowMovedBy()
            guard pages else {
                return ListViewDelivery(
                    start: 0,
                    rows: rows,
                    topRowMovedBy: movedBy
                )
            }
            let delivery = BridgeListQueries<Row>
                .fixedDelivery(
                    first: shown.lowerBound,
                    last: shown.upperBound,
                    rows: rows
                )
            delivered = Delivered(
                start: delivery.start,
                limit: wanted.limit,
                count: delivery.rows.count
            )
            return ListViewDelivery(
                start: delivery.start,
                rows: delivery.rows,
                topRowMovedBy: movedBy
            )
        }
    }
#endif
