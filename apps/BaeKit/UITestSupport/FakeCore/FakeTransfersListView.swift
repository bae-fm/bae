#if DEBUG
    import BaeKit
    import Foundation

    /// A window into the rows the test gave in list order. The start is an
    /// absolute list position, including when the caller jumps past prior rows.
    final class FakeTransfersListView: TransfersListViewSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeTransfersListView>
        private let lock = NSLock()
        private var rows: BridgeTransfersListRows
        private var range: Range<UInt64>?
        private var lastWindow: BridgeTransfersListView?

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            rows: BridgeTransfersListRows,
            first: UInt64,
            last: UInt64
        ) {
            self.line = line
            self.rows = rows
            values = PullQueue(
                line: line,
                name: "TransfersListViewSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            let initial = Self.windowRange(first: first, last: last)
            range = initial
            super.init(noHandle: TransfersListViewSubscription.NoHandle())
            publishWindow(in: initial)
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
                let visible = Self.windowRange(first: first, last: last)
                range = visible
                publishWindow(in: visible)
            }
        }

        func oweRows(_ rows: BridgeTransfersListRows) {
            lock.withLock {
                guard let range else { return }
                self.rows = rows
                publishWindow(in: range)
            }
        }

        override func cancel() async throws {
            lock.withLock { range = nil }
            try await values.cancelWhenHandedOn()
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
        private func publishWindow(in range: Range<UInt64>) {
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

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            count: BridgeTransfersListCount
        ) {
            values = PullQueue(
                line: line,
                name: "TransfersListCountSubscription",
                arguments: arguments,
                owesFirstAnswer: true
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
        override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }

    extension BridgeTransfersListRows {
        var countValue: BridgeTransfersListCount {
            let rows: UInt64
            let extra: BridgeTransfersListCountExtra
            switch self {
            case .downloads(let entries):
                rows = UInt64(entries.count)
                extra = .none
            case .phoneReleases(let releases):
                rows = UInt64(releases.count)
                extra = .storage(
                    totalSize: releases.reduce(0) { $0 + $1.totalSize },
                    searching: false
                )
            case .storage:
                preconditionFailure(
                    "the Storage Manager's count carries its search, which FakeStorageManager gives"
                )
            }
            return BridgeTransfersListCount(
                rows: rows,
                items: rows,
                extra: extra
            )
        }

        fileprivate func window(in range: Range<UInt64>)
            -> BridgeTransfersListView
        {
            switch self {
            case .downloads(let rows):
                let slice = slice(range, count: rows.count)
                return BridgeTransfersListView(
                    start: UInt64(slice.lowerBound),
                    rows: .downloads(rows: Array(rows[slice]))
                )
            case .phoneReleases(let rows):
                let slice = slice(range, count: rows.count)
                return BridgeTransfersListView(
                    start: UInt64(slice.lowerBound),
                    rows: .phoneReleases(rows: Array(rows[slice]))
                )
            case .storage(let rows):
                let slice = slice(range, count: rows.count)
                return BridgeTransfersListView(
                    start: UInt64(slice.lowerBound),
                    rows: .storage(rows: Array(rows[slice]))
                )
            }
        }

        private func slice(_ range: Range<UInt64>, count: Int) -> Range<Int> {
            let limit = range.upperBound - range.lowerBound
            let start = range.lowerBound < UInt64(count) ? range.lowerBound : 0
            return Int(start)..<Int(min(start + limit, UInt64(count)))
        }
    }
#endif
