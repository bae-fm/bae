#if DEBUG
    import BaeKit
    import Foundation

    /// A window into the rows the test gave in list order. The start is an
    /// absolute list position, including when the caller jumps past prior rows.
    final class FakeTransfersListView: TransfersListViewSubscription,
        @unchecked Sendable
    {
        enum Rows {
            case downloads([BridgeDownloadOp])
            case releases([BridgePhoneReleaseRow])

            var countValue: BridgeTransfersListCount {
                switch self {
                case .downloads(let rows):
                    let count = UInt64(rows.count)
                    return BridgeTransfersListCount(
                        rows: count,
                        items: count,
                        extra: .none
                    )
                case .releases(let rows):
                    let count = UInt64(rows.count)
                    let bytes = rows.reduce(UInt64(0)) { $0 + $1.totalSize }
                    return BridgeTransfersListCount(
                        rows: count,
                        items: count,
                        extra: .storage(totalSize: bytes, searching: false)
                    )
                }
            }

            func window(in range: Range<UInt64>) -> BridgeTransfersListView {
                switch self {
                case .downloads(let rows):
                    let range = slice(range, count: rows.count)
                    return BridgeTransfersListView(
                        start: UInt64(range.lowerBound),
                        rows: .downloads(rows: Array(rows[range]))
                    )
                case .releases(let rows):
                    let range = slice(range, count: rows.count)
                    return BridgeTransfersListView(
                        start: UInt64(range.lowerBound),
                        rows: .phoneReleases(rows: Array(rows[range]))
                    )
                }
            }

            private func slice(_ range: Range<UInt64>, count: Int) -> Range<Int>
            {
                Int(
                    min(range.lowerBound, UInt64(count))
                )..<Int(min(range.upperBound, UInt64(count)))
            }
        }

        private let line: OwedAnswers
        private let values: PullQueue<BridgeTransfersListView>
        private let lock = NSLock()
        private var rows: Rows
        private var range: Range<UInt64>?
        private var lastWindow: BridgeTransfersListView?

        init(line: OwedAnswers, rows: Rows, first: UInt64, last: UInt64) {
            self.line = line
            self.rows = rows
            values = PullQueue(
                line: line,
                name: "TransfersListViewSubscription"
            )
            range = Self.windowRange(first: first, last: last)
            super.init(noHandle: TransfersListViewSubscription.NoHandle())
            publishWindow()
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake transfer window needs fixture rows")
        }

        override func next() async throws -> BridgeTransfersListView {
            try await values.next()
        }

        override func setVisible(first: UInt64, last: UInt64) {
            line.record("transfers.setVisible", "\(first), \(last)")
            lock.withLock {
                guard range != nil else { return }
                range = Self.windowRange(first: first, last: last)
                publishWindow()
            }
        }

        func oweRows(_ rows: Rows) {
            lock.withLock {
                self.rows = rows
                publishWindow()
            }
        }

        override func cancel() async throws {
            lock.withLock {
                range = nil
                values.cancel()
            }
        }

        private static func windowRange(first: UInt64, last: UInt64) -> Range<
            UInt64
        > {
            let firstRow = min(first, last)
            let end = max(first, last) + 1
            let visibleCount = end - firstRow
            let start = firstRow - min(firstRow, visibleCount)
            return start..<(start + 3 * visibleCount)
        }

        /// Call under `lock` after the subscription has been handed to the app.
        private func publishWindow() {
            guard let range else { return }
            let window = rows.window(in: range)
            guard
                window.start != lastWindow?.start
                    || window.rows != lastWindow?.rows
            else {
                return
            }
            lastWindow = window
            values.owe(window)
        }
    }

    final class FakeTransfersListCount: TransfersListCountSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeTransfersListCount>

        init(line: OwedAnswers, count: BridgeTransfersListCount) {
            values = PullQueue(
                line: line,
                name: "TransfersListCountSubscription"
            )
            values.owe(count)
            super.init(noHandle: TransfersListCountSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake transfer count needs fixture rows")
        }

        func owe(_ count: BridgeTransfersListCount) { values.owe(count) }
        override func next() async throws -> BridgeTransfersListCount {
            try await values.next()
        }
        override func cancel() async throws { values.cancel() }
    }
#endif
