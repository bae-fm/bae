#if DEBUG && os(macOS)
    import BaeKit

    /// The Storage sheet's read of a release's files, `releaseFiles`: it shows
    /// nothing until `setRequest` names a release, which owes the files the
    /// test gave that request.
    final class FakeReleaseFilesRead: ReleaseFilesSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let read:
            SelectedRead<BridgeReleaseFilesRequest, BridgeReleaseFilesSnapshot>

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeReleaseFilesRequest) throws ->
                [BridgeFile]?
        ) {
            self.line = line
            read = SelectedRead(
                line: line,
                name: "ReleaseFilesSubscription",
                setIdCall: "releaseFiles.setRequest",
                awaitsFirstAnswer: false
            ) { request in
                BridgeReleaseFilesSnapshot(
                    request: request,
                    files: try answer(request)
                )
            }
            super.init(noHandle: ReleaseFilesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        /// Reads `request` from now on; `nil` reads nothing, as core's does.
        override func setRequest(request: BridgeReleaseFilesRequest?) throws {
            guard let request else {
                line.record("releaseFiles.setRequest", "nil")
                return
            }
            read.setId(request)
        }

        func changed(releaseId: String) {
            read.changed { $0.releaseId == releaseId }
        }

        override func next() async throws -> BridgeReleaseFilesSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
