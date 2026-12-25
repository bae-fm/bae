#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The people lists' reads that the app opened, and the artist search
    /// matches that a test changed.
    final class FakePeopleListReads: Sendable {
        private let line: OwedAnswers
        private let changed = Recorded<[String: [BridgeArtistSearchResult]]>(
            [:]
        )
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

        /// What a test changed the matches of the search for `text` to.
        func changedArtistMatches(for text: String)
            -> [BridgeArtistSearchResult]?
        {
            changed.value[text]
        }

        /// Changes the matches of the search for `text`, which its open reads
        /// then owe.
        func publish(
            _ matches: [BridgeArtistSearchResult],
            forArtistSearch text: String
        ) {
            changed.change { $0[text] = matches }
            let list = BridgePeopleList.artistSearch(text: text)
            for read in views.all where read.list == list {
                read.owe(
                    BridgePeopleListView(
                        start: 0,
                        rows: .artistSearch(rows: matches)
                    )
                )
            }
            let rows = UInt64(matches.count)
            for read in counts.all where read.list == list {
                read.owe(BridgePeopleListCount(rows: rows, items: rows))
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

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func next() async throws -> BridgePeopleListView {
            try await values.next()
        }

        /// The window follows the rows on screen; the fake owes the whole list
        /// in its first value, so a move owes nothing.
        override func setVisible(first: UInt64, last: UInt64) {
            line.record("peopleList.setVisible", "\(first), \(last)")
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
