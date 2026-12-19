#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Each source's part of one candidate's typed search, which the test hands on once the app reads it.
    final class FakeCandidateSearchSourcesRead:
        CandidateSearchSourcesSubscription,
        @unchecked Sendable
    {
        let values: PullQueue<BridgeSearchSources>

        init(line: OwedAnswers, key: Data) {
            values = PullQueue(
                line: line,
                name: "CandidateSearchSourcesSubscription",
                arguments: .of(key.base64EncodedString()),
                owesFirstAnswer: true
            )
            super.init(noHandle: CandidateSearchSourcesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:key:)")
        }

        override func next() async throws -> BridgeSearchSources {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
