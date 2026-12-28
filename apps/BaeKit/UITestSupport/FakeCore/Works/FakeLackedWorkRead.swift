#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The read of the page of a work the library lacks, which answers when a view selects
    /// a work.
    final class FakeLackedWorkRead: LackedWorkSubscription,
        @unchecked Sendable
    {
        private let read: SelectedRead<String, BridgeLackedWorkSnapshot>

        /// `pages` maps the id a view selects to its page.
        init(
            line: OwedAnswers,
            pages: Recorded<[String: BridgeLackedWork]>
        ) {
            read = SelectedRead(
                line: line,
                name: "LackedWorkSubscription",
                setIdCall: "lackedWork.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeLackedWorkSnapshot(id: id, value: pages.value[id])
            }
            super.init(noHandle: LackedWorkSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:pages:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        override func next() async throws -> BridgeLackedWorkSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
