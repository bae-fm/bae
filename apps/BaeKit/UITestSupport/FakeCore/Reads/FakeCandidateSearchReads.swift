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

    /// The match cards of one candidate's typed search, which the test hands on once the app reads it.
    final class FakeCandidateSearchCardsRead: CandidateSearchCardsSubscription,
        @unchecked Sendable
    {
        let values: PullQueue<BridgeSearchCards>

        init(line: OwedAnswers, key: Data) {
            values = PullQueue(
                line: line,
                name: "CandidateSearchCardsSubscription",
                arguments: .of(key.base64EncodedString()),
                owesFirstAnswer: true
            )
            super.init(noHandle: CandidateSearchCardsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:key:)")
        }

        override func next() async throws -> BridgeSearchCards {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
