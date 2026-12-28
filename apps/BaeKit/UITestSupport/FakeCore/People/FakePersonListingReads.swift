#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A read of the listing of one person's page: the sections with what the
    /// catalogs list, and each list's state.
    final class FakePersonListingRead: PersonListingSubscription,
        @unchecked Sendable
    {
        /// The person whose page has the sections.
        let personId: String
        private let values: PullQueue<BridgePersonListing>

        init(
            line: OwedAnswers,
            personId: String,
            arguments: ReadArguments,
            result: Result<BridgePersonListing, any Error>
        ) {
            self.personId = personId
            values = PullQueue(
                line: line,
                name: "PersonListingSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: PersonListingSubscription.NoHandle())
        }

        /// The next pull answers `listing`, once the test hands it on.
        func owe(_ listing: BridgePersonListing) {
            values.owe(listing)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake read is made by init(line:personId:arguments:result:)"
            )
        }

        override func next() async throws -> BridgePersonListing {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }

    /// One section's list on one person's page.
    struct FakeListedSection: Hashable, CustomStringConvertible {
        let personId: String
        let section: BridgeCataloguedSection

        var description: String { "\(personId), \(section)" }
    }

    /// The rows of a section's list with what the catalogs list, or their
    /// read's failure, owed once and then again each time a test changes them.
    final class FakePersonListingView: PersonListingViewSubscription,
        @unchecked Sendable
    {
        let list: FakeListedSection
        private let line: OwedAnswers
        private let values: PullQueue<BridgePersonListingView>

        init(
            line: OwedAnswers,
            list: FakeListedSection,
            answer: Result<BridgePersonListingView, any Error>
        ) {
            self.line = line
            self.list = list
            values = PullQueue(
                line: line,
                name: "PersonListingViewSubscription",
                arguments: .of("\(list)"),
                owesFirstAnswer: true
            )
            values.owe(answer)
            super.init(noHandle: PersonListingViewSubscription.NoHandle())
        }

        /// The next pull answers `view`, once the test hands it on.
        func owe(_ view: BridgePersonListingView) {
            values.owe(view)
        }

        /// The next pull fails with `error`, once the test hands it on.
        func owe(failure error: any Error) {
            values.owe(failure: error)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake read is made by init(line:list:answer:)"
            )
        }

        override func next() async throws -> BridgePersonListingView {
            try await values.next()
        }

        /// The window follows the rows on screen; the fake owes the whole list
        /// in its first value, so a move owes nothing.
        override func setVisible(rows: BridgeRowsOnScreen) {
            line.record("peopleList.setVisible", "\(list), \(rows.recorded)")
        }

        override func cancel() async throws { values.cancel() }
    }

    /// The listing reads that the app opened, and the lists' rows that a test
    /// changed.
    final class FakePersonListingReads: Sendable {
        private let line: OwedAnswers
        private let changed = Recorded<
            [FakeListedSection: BridgePersonListingView]
        >([:])
        private let listings = CallLog<FakePersonListingRead>()
        private let views = CallLog<FakePersonListingView>()
        private let counts = CallLog<FakePersonListingCount>()

        init(line: OwedAnswers) {
            self.line = line
        }

        /// A read of the listing of the page of `personId`.
        func listing(
            personId: String,
            tilesPerRow: UInt64,
            result: Result<BridgePersonListing, any Error>
        ) -> FakePersonListingRead {
            let read = FakePersonListingRead(
                line: line,
                personId: personId,
                arguments: .of("\(personId), \(tilesPerRow)"),
                result: result
            )
            listings.record(read)
            return read
        }

        /// A read of the rows of `list`, which answers `answer` first.
        func view(
            of list: FakeListedSection,
            answer: Result<BridgePersonListingView, any Error>
        ) -> FakePersonListingView {
            let read = FakePersonListingView(
                line: line,
                list: list,
                answer: answer
            )
            views.record(read)
            return read
        }

        /// A read of the count of `list`, which answers `value` first.
        func count(of list: FakeListedSection, value: BridgePeopleListCount)
            -> FakePersonListingCount
        {
            let read = FakePersonListingCount(
                line: line,
                list: list,
                value: value
            )
            counts.record(read)
            return read
        }

        /// What a test changed the rows of `list` to.
        func changedView(of list: FakeListedSection) -> BridgePersonListingView?
        {
            changed.value[list]
        }

        /// Makes the open listing reads of `personId` owe `listing`.
        func publish(_ listing: BridgePersonListing, personId: String) {
            for read in listings.all where read.personId == personId {
                read.owe(listing)
            }
        }

        /// Changes the rows of `list` to `view`, which its open reads then
        /// owe with their count.
        func publish(
            _ view: BridgePersonListingView,
            of list: FakeListedSection
        ) {
            changed.change { $0[list] = view }
            for read in views.all where read.list == list {
                read.owe(view)
            }
            let count = view.rows.listCount
            for read in counts.all where read.list == list {
                read.owe(count)
            }
        }

        /// Makes the open reads of the rows of `list` owe the failure `error`.
        func fail(_ error: any Error, of list: FakeListedSection) {
            for read in views.all where read.list == list {
                read.owe(failure: error)
            }
        }
    }

    extension [BridgeListedItem] {
        /// The count of a list that has these rows. A work's part is a row
        /// and no item of its own.
        var listCount: BridgePeopleListCount {
            let parts = count {
                if case .work(let work) = $0 {
                    work.part
                }
                else {
                    false
                }
            }
            return BridgePeopleListCount(
                rows: UInt64(count),
                items: UInt64(count - parts)
            )
        }
    }

    /// How many rows a section's list has, owed once and then again each time
    /// a test changes it.
    final class FakePersonListingCount: PeopleListCountSubscription,
        @unchecked Sendable
    {
        let list: FakeListedSection
        private let values: PullQueue<BridgePeopleListCount>

        init(
            line: OwedAnswers,
            list: FakeListedSection,
            value: BridgePeopleListCount
        ) {
            self.list = list
            values = PullQueue(
                line: line,
                name: "PeopleListCountSubscription",
                arguments: .of("\(list)"),
                owesFirstAnswer: true
            )
            values.owe(value)
            super.init(noHandle: PeopleListCountSubscription.NoHandle())
        }

        /// The next pull answers `count`, once the test hands it on.
        func owe(_ count: BridgePeopleListCount) {
            values.owe(count)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:list:value:)")
        }

        override func next() async throws -> BridgePeopleListCount {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
