#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The read `PlaylistsEmptySubscription` over the fake core's playlists,
    /// or only the person's own: it owes whether there are none, and owes it
    /// again after a change that makes the answer differ, or after any change
    /// that follows a failure, as core's live query does.
    final class FakePlaylistsEmptyRead: PlaylistsEmptySubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<Bool>
        private let lock = NSLock()
        /// The answer this read last owed; nil where it last owed a failure.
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
            // The list's read asks of every playlist, not the person's own.
            state.observeListFailures { [weak self] failed, error in
                guard failed == .empty, !own else { return }
                self?.oweFailure(error)
            }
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

        private func oweFailure(_ error: BridgeError) {
            lock.withLock {
                owed = nil
                values.owe(failure: error)
            }
        }

        override func next() async throws -> Bool {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
