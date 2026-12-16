#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the album page's reads, `albumHead`: it shows nothing until `setId`, which
    /// owes the value the test gave for that id, and then each value its
    /// test owes it.
    final class FakeAlbumHeadRead: AlbumHeadSubscription, @unchecked Sendable {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeAlbumHeadSnapshot>
        private let answer: @Sendable (String) -> BridgeAlbumHead?
        private let selected = Recorded<String?>(nil)

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) -> BridgeAlbumHead?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(line: line, name: "AlbumHeadSubscription")
            super.init(noHandle: AlbumHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("albumHead.setId", "\(id)")
            selected.change { $0 = id }
            values.owe(BridgeAlbumHeadSnapshot(id: id, value: answer(id)))
        }

        func changed(id: String) {
            if selected.value == id {
                values.owe(BridgeAlbumHeadSnapshot(id: id, value: answer(id)))
            }
        }

        override func next() async throws -> BridgeAlbumHeadSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
