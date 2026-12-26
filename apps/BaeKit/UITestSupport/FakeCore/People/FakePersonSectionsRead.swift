#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The sections the page of one person has, owed once and then again each
    /// time a test changes them.
    final class FakePersonSectionsRead: PersonSectionsSubscription,
        @unchecked Sendable
    {
        /// The person whose page has the sections.
        let personId: String
        private let values: PullQueue<BridgePersonSections>

        init(
            line: OwedAnswers,
            personId: String,
            arguments: ReadArguments,
            result: Result<BridgePersonSections, any Error>
        ) {
            self.personId = personId
            values = PullQueue(
                line: line,
                name: "PersonSectionsSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: PersonSectionsSubscription.NoHandle())
        }

        /// The next pull answers `sections`, once the test hands it on.
        func owe(_ sections: BridgePersonSections) {
            values.owe(sections)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake read is made by init(line:personId:arguments:result:)"
            )
        }

        override func next() async throws -> BridgePersonSections {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
