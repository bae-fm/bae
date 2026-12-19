#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The playlists that a track can be added to, owed once when the sheet opens.
    final class FakePlaylistAddTargets: PlaylistAddTargetsSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<[BridgePlaylistCard]>

        init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "PlaylistAddTargetsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            values.owe([])
            super.init(noHandle: PlaylistAddTargetsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        override func next() async throws -> [BridgePlaylistCard] {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
