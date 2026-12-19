#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The match cards of one candidate's identify state, which the test hands on once the app reads it.
    final class FakeCandidateCardsRead: CandidateCardsSubscription,
        @unchecked Sendable
    {
        let values: PullQueue<BridgeCandidateCards>

        init(line: OwedAnswers, key: Data) {
            values = PullQueue(
                line: line,
                name: "CandidateCardsSubscription",
                arguments: .of(key.base64EncodedString()),
                owesFirstAnswer: true
            )
            super.init(noHandle: CandidateCardsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:key:)")
        }

        override func next() async throws -> BridgeCandidateCards {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
