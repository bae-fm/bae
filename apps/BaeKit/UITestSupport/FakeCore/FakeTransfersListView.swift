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
            shown: BridgeRowsOnScreen
        ) {
            self.line = line
            self.rows = rows
            values = PullQueue(
                line: line,
                name: "TransfersListViewSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            window = FakeListWindow(pages: true, shown: shown)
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
                if window?.show(shown) == true { publishWindow() }
            }
        }

        func oweRows(_ rows: BridgeTransfersListRows) {
            lock.withLock {
                if var window {
                    rows.follow(from: self.rows, in: &window)
                    self.window = window
                }
                self.rows = rows
                publishWindow()
            }
        }

        override func cancel() async throws {
            lock.withLock { window = nil }
            try await values.cancelWhenHandedOn()
        }

        /// Call under `lock` after the subscription has been handed to the app.
        private func publishWindow() {
            guard var paged = window else { return }
            let view = rows.view(in: &paged)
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

        /// Move `window` with its top row as the list's rows change from
        /// `before` to these.
        fileprivate func follow(
            from before: Self,
            in window: inout FakeListWindow
        ) {
            switch (before, self) {
            case (.downloads(let before), .downloads(let rows)):
                window.follow(from: before, to: rows)
            case (.phoneReleases(let before), .phoneReleases(let rows)):
                window.follow(from: before, to: rows)
            case (.storage(let before), .storage(let rows)):
                window.follow(from: before, to: rows)
            default:
                preconditionFailure("a list's rows stay of one kind")
            }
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
                    topRowMovedBy: Int64(delivery.topRowMovedBy)
                )
            case .phoneReleases(let rows):
                let delivery = window.delivery(of: rows)
                return BridgeTransfersListView(
                    start: UInt64(delivery.start),
                    rows: .phoneReleases(rows: delivery.rows),
                    topRowMovedBy: Int64(delivery.topRowMovedBy)
                )
            case .storage(let rows):
                let delivery = window.delivery(of: rows)
                return BridgeTransfersListView(
                    start: UInt64(delivery.start),
                    rows: .storage(rows: delivery.rows),
                    topRowMovedBy: Int64(delivery.topRowMovedBy)
                )
            }
        }
    }
#endif
