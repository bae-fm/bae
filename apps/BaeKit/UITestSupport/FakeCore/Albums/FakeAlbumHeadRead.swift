#if DEBUG
    import BaeKit

    /// One of the album page's reads, `albumHead`: it shows nothing until `setId`, which
    /// owes the value the test gave for that id, and then each value its
    /// test owes it.
    final class FakeAlbumHeadRead: AlbumHeadSubscription, @unchecked Sendable {
        private let read: SelectedRead<String, BridgeAlbumHeadSnapshot>

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgeAlbumHead?
        ) {
            read = SelectedRead(
                line: line,
                name: "AlbumHeadSubscription",
                setIdCall: "albumHead.setId",
                awaitsFirstAnswer: true
            ) { id in
                BridgeAlbumHeadSnapshot(id: id, value: answer(id))
            }
            super.init(noHandle: AlbumHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws { read.setId(id) }

        func changed(id: String) { read.changed(id: id) }

        override func next() async throws -> BridgeAlbumHeadSnapshot {
            try await read.next()
        }

        override func cancel() async throws { try await read.cancel() }
    }
#endif
