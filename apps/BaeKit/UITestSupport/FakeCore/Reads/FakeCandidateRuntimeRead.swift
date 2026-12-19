#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What identification shows of one candidate, which the test hands on once the app reads it.
    final class FakeCandidateRuntimeRead: CandidateRuntimeSubscription,
        @unchecked Sendable
    {
        let values: PullQueue<BridgeCandidateRuntimeSnapshot>

        init(line: OwedAnswers, key: Data) {
            values = PullQueue(
                line: line,
                name: "CandidateRuntimeSubscription",
                arguments: .of(key.base64EncodedString()),
                owesFirstAnswer: true
            )
            super.init(noHandle: CandidateRuntimeSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:key:)")
        }

        override func next() async throws -> BridgeCandidateRuntimeSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
