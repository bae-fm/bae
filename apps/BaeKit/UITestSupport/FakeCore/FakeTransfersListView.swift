#if DEBUG
    import BaeKit
    import BaeKitServices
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
        /// Nil once the read is cancelled.
        private var window: FakeListWindow?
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
            window = FakeListWindow(pages: true, first: first, last: last)
            super.init(noHandle: TransfersListViewSubscription.NoHandle())
            publishWindow()
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake transfer window needs fixture rows")
        }

        override func next() async throws -> BridgeTransfersListView {
            try await values.next()
        }

        override func setVisible(rows shown: BridgeRowsOnScreen) {
            line.record("transfers.setVisible", shown.recorded)
            lock.withLock {
                guard
                    window?.show(first: shown.first, last: shown.last) == true
                else {
                    return
                }
                publishWindow()
            }
        }

        func oweRows(
            _ rows: BridgeTransfersListRows,
            movingTopRowBy moved: Int64 = 0
        ) {
            lock.withLock {
                self.rows = rows
                publishWindow(topRowMovedBy: moved)
            }
        }

        override func cancel() async throws {
            lock.withLock { window = nil }
            try await values.cancelWhenHandedOn()
        }

        /// Call under `lock` after the subscription has been handed to the app.
        private func publishWindow(topRowMovedBy: Int64 = 0) {
            guard var paged = window else { return }
            var view = rows.view(in: &paged)
            view.topRowMovedBy = topRowMovedBy
            window = paged
            guard
                view.start != lastWindow?.start
                    || view.rows != lastWindow?.rows
            else {
                return
            }
            lastWindow = view
            values.owe(view)
        }
    }

    final class FakeTransfersListCount: TransfersListCountSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeTransfersListCount>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            answer: Result<BridgeTransfersListCount, any Error>
        ) {
            values = PullQueue(
                line: line,
                name: "TransfersListCountSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(answer)
            super.init(noHandle: TransfersListCountSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake transfer count needs fixture rows")
        }

        func owe(_ count: BridgeTransfersListCount) { values.owe(count) }
        func owe(_ answer: Result<BridgeTransfersListCount, any Error>) {
            values.owe(answer)
        }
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
                    "the Storage Manager's count carries its search, which FakeStorageList gives"
                )
            }
            return BridgeTransfersListCount(
                rows: rows,
                items: rows,
                extra: extra
            )
        }

        fileprivate func view(in window: inout FakeListWindow)
            -> BridgeTransfersListView
        {
            switch self {
            case .downloads(let rows):
                let delivery = window.delivery(of: rows)
                return BridgeTransfersListView(
                    start: UInt64(delivery.start),
                    rows: .downloads(rows: delivery.rows),
                    topRowMovedBy: 0
                )
            case .phoneReleases(let rows):
                let delivery = window.delivery(of: rows)
                return BridgeTransfersListView(
                    start: UInt64(delivery.start),
                    rows: .phoneReleases(rows: delivery.rows),
                    topRowMovedBy: 0
                )
            case .storage(let rows):
                let delivery = window.delivery(of: rows)
                return BridgeTransfersListView(
                    start: UInt64(delivery.start),
                    rows: .storage(rows: delivery.rows),
                    topRowMovedBy: 0
                )
            }
        }
    }
#endif
