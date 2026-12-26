#if DEBUG && os(macOS)
    import BaeKit
    import Foundation

    final class FakeInvalidCandidateHeadRead: InvalidCandidateHeadSubscription,
        @unchecked Sendable
    {
        private let read: SelectedRead<Data, BridgeInvalidCandidateHeadSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (Data) throws -> BridgeInvalidCandidate?
        ) {
            read = SelectedRead(
                line: line,
                name: "InvalidCandidateHeadSubscription",
                setIdCall: "invalidCandidateHead.setId",
                awaitsFirstAnswer: true,
                describeId: { $0.base64EncodedString() },
                snapshot: { id in
                    BridgeInvalidCandidateHeadSnapshot(
                        id: id,
                        value: try answer(id)
                    )
                }
            )
            super.init(noHandle: InvalidCandidateHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: Data) throws { read.setId(id) }

        override func next() async throws -> BridgeInvalidCandidateHeadSnapshot
        {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
