#if DEBUG && os(macOS)
    import BaeKit
    import Foundation

    final class FakeInvalidCandidateImagesRead:
        InvalidCandidateImagesSubscription, @unchecked Sendable
    {
        private let read:
            SelectedRead<Data, BridgeInvalidCandidateImagesSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (Data) throws -> BridgeCandidateImages?
        ) {
            read = SelectedRead(
                line: line,
                name: "InvalidCandidateImagesSubscription",
                setIdCall: "invalidCandidateImages.setId",
                awaitsFirstAnswer: true,
                describeId: { $0.base64EncodedString() },
                snapshot: { id in
                    BridgeInvalidCandidateImagesSnapshot(
                        id: id,
                        value: try answer(id)
                    )
                }
            )
            super.init(noHandle: InvalidCandidateImagesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: Data) throws { read.setId(id) }

        override func next() async throws
            -> BridgeInvalidCandidateImagesSnapshot
        {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
