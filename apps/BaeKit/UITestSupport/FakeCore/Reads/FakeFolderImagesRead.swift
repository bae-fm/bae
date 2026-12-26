#if DEBUG && os(macOS)
    import BaeKit
    import Foundation

    /// The pictures of a folder that its lightbox shows, for the folder and
    /// picture the app asks for.
    final class FakeFolderImagesRead: FolderImagesSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let read:
            SelectedRead<BridgeFolderImagesRequest, BridgeFolderImagesSnapshot>

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeFolderImagesRequest) throws ->
                BridgeFolderImages
        ) {
            self.line = line
            read = SelectedRead(
                line: line,
                name: "FolderImagesSubscription",
                setIdCall: "folderImages.setRequest",
                awaitsFirstAnswer: false,
                describeId: {
                    "\($0.candidateKey.base64EncodedString()), \(String(describing: $0.focus))"
                },
                snapshot: { request in
                    BridgeFolderImagesSnapshot(
                        request: request,
                        images: try answer(request)
                    )
                }
            )
            super.init(noHandle: FolderImagesSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setRequest(request: BridgeFolderImagesRequest?) throws {
            guard let request else {
                line.record("folderImages.setRequest", "nil")
                return
            }
            read.setId(request)
        }

        override func next() async throws -> BridgeFolderImagesSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
