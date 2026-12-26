#if DEBUG && os(macOS)
    import BaeKit
    import Foundation

    final class FakeInvalidCandidateFilesRead:
        InvalidCandidateFilesSubscription, @unchecked Sendable
    {
        private let read:
            SelectedRead<Data, BridgeInvalidCandidateFilesSnapshot>

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (Data) throws ->
                BridgeInvalidCandidateFiles?
        ) {
            read = SelectedRead(
                line: line,
                name: "InvalidCandidateFilesSubscription",
                setIdCall: "invalidCandidateFiles.setId",
                awaitsFirstAnswer: true,
                describeId: { $0.base64EncodedString() },
                snapshot: { id in
                    BridgeInvalidCandidateFilesSnapshot(
                        id: id,
                        value: try answer(id)
                    )
                }
            )
            super.init(noHandle: InvalidCandidateFilesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: Data) throws { read.setId(id) }

        /// Owes the read `key`'s files again when it reads them.
        func changed(_ key: Data) { read.changed(id: key) }

        override func next() async throws -> BridgeInvalidCandidateFilesSnapshot
        {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
