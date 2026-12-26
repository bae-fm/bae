#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The people lists' reads that the app opened, and the lists' rows that a
    /// test changed.
    final class FakePeopleListReads: Sendable {
        private let line: OwedAnswers
        private let changed = Recorded<
            [BridgePeopleList: BridgePeopleListRows]
        >([:])
        private let views = CallLog<FakePeopleListView>()
        private let counts = CallLog<FakePeopleListCount>()

        init(line: OwedAnswers) {
            self.line = line
        }

        /// A read of the rows of `list`, which answers `answer` first.
        func view(
            of list: BridgePeopleList,
            answer: Result<BridgePeopleListView, any Error>
        ) -> FakePeopleListView {
            let read = FakePeopleListView(
                line: line,
                list: list,
                answer: answer
            )
            views.record(read)
            return read
        }

        /// A read of the count of `list`, which answers `value` first.
        func count(of list: BridgePeopleList, value: BridgePeopleListCount)
            -> FakePeopleListCount
        {
            let read = FakePeopleListCount(
                line: line,
                list: list,
                value: value
            )
            counts.record(read)
            return read
        }

        /// Makes the open reads of the rows of `list` owe the failure `error`.
        func fail(_ error: any Error, of list: BridgePeopleList) {
            for read in views.all where read.list == list {
                read.owe(failure: error)
            }
        }

        /// What a test changed the rows of `list` to.
        func changedRows(of list: BridgePeopleList) -> BridgePeopleListRows? {
            changed.value[list]
        }

        /// Changes the rows of `list` to `rows`, `count` of them, which its
        /// open reads then owe.
        func publish(
            _ rows: BridgePeopleListRows,
            count: Int,
            of list: BridgePeopleList
        ) {
            changed.change { $0[list] = rows }
            for read in views.all where read.list == list {
                read.owe(
                    BridgePeopleListView(
                        start: 0,
                        rows: rows,
                        topRowMovedTo: nil
                    )
                )
            }
            let count = UInt64(count)
            for read in counts.all where read.list == list {
                read.owe(BridgePeopleListCount(rows: count, items: count))
            }
        }
    }

    /// The rows of a people list, or their read's failure, owed once and then
    /// again each time a test changes them.
    final class FakePeopleListView: PeopleListViewSubscription,
        @unchecked Sendable
    {
        /// The list whose rows the read answers.
        let list: BridgePeopleList
        private let line: OwedAnswers
        private let values: PullQueue<BridgePeopleListView>

        init(
            line: OwedAnswers,
            list: BridgePeopleList,
            answer: Result<BridgePeopleListView, any Error>
        ) {
            self.line = line
            self.list = list
            values = PullQueue(
                line: line,
                name: "PeopleListViewSubscription",
                arguments: .of("\(list)"),
                owesFirstAnswer: true
            )
            values.owe(answer)
            super.init(noHandle: PeopleListViewSubscription.NoHandle())
        }

        /// The next pull answers `view`, once the test hands it on.
        func owe(_ view: BridgePeopleListView) {
            values.owe(view)
        }

        /// The next pull fails with `error`, once the test hands it on.
        func owe(failure error: any Error) {
            values.owe(failure: error)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func next() async throws -> BridgePeopleListView {
            try await values.next()
        }

        /// The window follows the rows on screen; the fake owes the whole list
        /// in its first value, so a move owes nothing.
        override func setVisible(rows: BridgeRowsOnScreen) {
            line.record("peopleList.setVisible", rows.recorded)
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
