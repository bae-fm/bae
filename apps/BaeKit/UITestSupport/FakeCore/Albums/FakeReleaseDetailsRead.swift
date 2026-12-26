#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The album page's details read, which answers when the page selects a release.
    final class FakeReleaseDetailsRead: ReleaseDetailsSubscription,
        @unchecked Sendable
    {
        private let read: SelectedRead<String, BridgeReleaseDetailsSnapshot>

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (String) throws -> BridgeReleaseDetails?
        ) {
            read = SelectedRead(
                line: line,
                name: "ReleaseDetailsSubscription",
                setIdCall: "releaseDetails.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeReleaseDetailsSnapshot(id: id, value: try answer(id))
            }
            super.init(noHandle: ReleaseDetailsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        func changed(id: String) { read.changed(id: id) }

        override func next() async throws -> BridgeReleaseDetailsSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
