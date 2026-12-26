#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The read of a release's pictures, `releaseGallery`.
    final class FakeReleaseGalleryRead: ReleaseGallerySubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeReleaseGallerySnapshot>
        private let answer:
            @Sendable (BridgeReleaseGalleryRequest) -> BridgeReleaseGallery
        private let requested = Recorded<BridgeReleaseGalleryRequest?>(nil)

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (BridgeReleaseGalleryRequest) ->
                BridgeReleaseGallery
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "ReleaseGallerySubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: ReleaseGallerySubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake gallery read is made by init(line:answer:)"
            )
        }

        override func setRelease(releaseId: String?, focus: BridgeCoverKey?)
            throws
        {
            guard let releaseId else {
                line.record(
                    "releaseGallery.setRelease",
                    "nil, \(String(describing: focus))"
                )
                return
            }
            let request = BridgeReleaseGalleryRequest(
                releaseId: releaseId,
                focus: focus
            )
            line.record("releaseGallery.setRelease", "\(request)")
            values.reads("\(request)")
            requested.change { $0 = request }
            owe(request)
        }

        func changed() {
            if let request = requested.value { owe(request) }
        }

        private func owe(_ request: BridgeReleaseGalleryRequest) {
            values.owe(
                BridgeReleaseGallerySnapshot(
                    request: request,
                    gallery: answer(request)
                )
            )
        }

        override func next() async throws -> BridgeReleaseGallerySnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
