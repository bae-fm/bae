#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the work page's reads, `workTracks`: it shows nothing until `setId`,
    /// which owes the rows of the tracks the test gave for that work, and
    /// then the rows again each time the current track's change marks one
    /// of them anew.
    final class FakeWorkTracksRead: WorkTracksSubscription, @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeWorkTracksSnapshot>
        private let answer: @Sendable (String) throws -> [BridgeListedTrack]?
        private let currentTrack: @Sendable () -> FakeCurrentTrack?
        private let shown = Recorded<String?>(nil)

        init(
            line: OwedAnswers,
            currentTrack: @escaping @Sendable () -> FakeCurrentTrack?,
            answer: @escaping @Sendable (String) throws -> [BridgeListedTrack]?
        ) {
            self.line = line
            self.currentTrack = currentTrack
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "WorkTracksSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: WorkTracksSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workTracks.setId", id)
            values.reads(id)
            let rows = try rows(of: id)
            shown.change { shown in
                shown = id
                values.owe(BridgeWorkTracksSnapshot(id: id, value: rows))
            }
        }

        /// The rows of the work's tracks, each marked as core's read marks
        /// it.
        private func rows(of id: String) throws -> [BridgeTrackRow]? {
            let current = currentTrack()
            return try answer(id)?
                .map {
                    BridgeTrackRow(
                        track: $0,
                        current: current.mark(of: $0.trackId)
                    )
                }
        }

        /// Owe the rows again when the change from `old` to `new` current
        /// track marks one of them anew, as core's read reruns, and owe the
        /// failure when the test's answer for the work throws, as core's
        /// read delivers it.
        func currentTrackChanged(
            from old: FakeCurrentTrack?,
            to new: FakeCurrentTrack?
        ) {
            shown.change { shown in
                guard let id = shown else { return }
                let rows: [BridgeTrackRow]?
                do { rows = try self.rows(of: id) }
                catch {
                    values.owe(failure: error)
                    return
                }
                // A work the test gives no tracks for has no row to mark.
                guard let rows,
                    old.changesAnyMark(to: new, of: rows.map(\.track.trackId))
                else { return }
                values.owe(BridgeWorkTracksSnapshot(id: id, value: rows))
            }
        }

        override func next() async throws -> BridgeWorkTracksSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
