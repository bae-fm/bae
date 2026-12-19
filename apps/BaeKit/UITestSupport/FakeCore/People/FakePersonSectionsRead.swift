#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The sections the page of one person has, owed once.
    final class FakePersonSectionsRead: PersonSectionsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgePersonSections>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            result: Result<BridgePersonSections, any Error>
        ) {
            values = PullQueue(
                line: line,
                name: "PersonSectionsSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(result)
            super.init(noHandle: PersonSectionsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:result:)")
        }

        override func next() async throws -> BridgePersonSections {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
