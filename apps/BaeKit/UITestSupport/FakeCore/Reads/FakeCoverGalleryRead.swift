#if DEBUG && os(macOS)
    import BaeKit
    import Foundation

    /// The covers an import candidate's picker offers, for the candidate and
    /// focus the app asks for.
    final class FakeCoverGalleryRead: CoverGallerySubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let read:
            SelectedRead<BridgeCoverGalleryRequest, BridgeCoverGallerySnapshot>

        init(_ candidates: FakeImportCandidates, line: OwedAnswers) {
            self.line = line
            read = candidates.coverGallery()
            super.init(noHandle: CoverGallerySubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake gallery read is made by init(_:line:)")
        }

        override func setCandidate(candidateKey: Data?, focus: BridgeCoverKey?)
            throws
        {
            guard let candidateKey else {
                line.record(
                    "coverGallery.setCandidate",
                    "nil, \(String(describing: focus))"
                )
                return
            }
            read.setId(.init(candidateKey: candidateKey, focus: focus))
        }

        override func next() async throws -> BridgeCoverGallerySnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
