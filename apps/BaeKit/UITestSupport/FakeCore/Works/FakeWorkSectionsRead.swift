#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the work page's reads, `workSections`: it shows nothing until `setId`,
    /// which owes the value the test gave for that work, and then each value
    /// its test owes it.
    final class FakeWorkSectionsRead: WorkSectionsSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeWorkSectionsSnapshot>
        private let answer: @Sendable (String) throws -> BridgeWorkSections?

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) throws -> BridgeWorkSections?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "WorkSectionsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: WorkSectionsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workSections.setId", id)
            values.reads(id)
            values.owe(
                BridgeWorkSectionsSnapshot(id: id, value: try answer(id))
            )
        }

        override func next() async throws -> BridgeWorkSectionsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
