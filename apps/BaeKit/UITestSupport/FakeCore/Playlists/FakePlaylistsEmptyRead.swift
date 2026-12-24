#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The read `PlaylistsEmptySubscription` over the fake core's playlists,
    /// or only the person's own: it owes whether there are none, and owes it
    /// again only after a change that makes the answer differ, as core's live
    /// query does.
    final class FakePlaylistsEmptyRead: PlaylistsEmptySubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>
        private let lock = NSLock()
        /// The answer this read last owed.
        private var owed: Bool?

        init(line: OwedAnswers, own: Bool, state: FakePlaylistState) {
            values = PullQueue<Bool>(
                line: line,
                name: "PlaylistsEmptySubscription",
                arguments: .of("\(own)"),
                owesFirstAnswer: true
            )
            super.init(noHandle: PlaylistsEmptySubscription.NoHandle())
            let answer: @Sendable () -> Bool = { [state] in
                own ? state.addTargets.isEmpty : state.listRows.isEmpty
            }
            oweChange(to: answer())
            state.observe { [weak self] in self?.oweChange(to: answer()) }
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:own:state:)")
        }

        private func oweChange(to isEmpty: Bool) {
            lock.withLock {
                guard isEmpty != owed else { return }
                owed = isEmpty
                values.owe(isEmpty)
            }
        }

        override func next() async throws -> Bool {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
