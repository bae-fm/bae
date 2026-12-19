#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The head of one candidate's typed search, which the test hands on once the app reads it.
    final class FakeCandidateSearchHeadRead: CandidateSearchHeadSubscription,
        @unchecked Sendable
    {
        let values: PullQueue<BridgeSearchHead>

        init(line: OwedAnswers, key: Data) {
            values = PullQueue(
                line: line,
                name: "CandidateSearchHeadSubscription",
                arguments: .of(key.base64EncodedString()),
                owesFirstAnswer: true
            )
            super.init(noHandle: CandidateSearchHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:key:)")
        }

        override func next() async throws -> BridgeSearchHead {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
