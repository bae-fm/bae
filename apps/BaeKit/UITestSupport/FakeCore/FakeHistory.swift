#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The plays History lists and the people its menu offers, as a test gives
    /// them: core's rows for everyone's plays or one person's, and the count
    /// with the menu of whose plays.
    public struct FakeHistory: Sendable {
        /// Every play, newest first.
        public let plays: [BridgeHistoryPlay]
        /// The people the menu offers after Everyone, this device's person
        /// first.
        public let people: [BridgeMemberRef]

        public init(plays: [BridgeHistoryPlay], people: [BridgeMemberRef]) {
            self.plays = plays
            self.people = people
        }

        /// A person as History's rows and menu name them.
        public static func person(_ name: String) -> BridgeMemberRef {
            BridgeMemberRef(
                member: "member-\(name.lowercased())",
                name: name,
                initials: String(name.prefix(1)),
                avatarVersion: nil
            )
        }

        /// The play `member` began at `time` of `day` in the device's
        /// calendar, of the track `trackId` of `album`, whose title and length
        /// are the album page's.
        public static func play(
            of album: FakeAlbumPage,
            trackId: String,
            by member: BridgeMemberRef,
            on day: BridgeDay,
            at time: (hour: Int, minute: Int)
        ) -> BridgeHistoryPlay {
            let calendar = Calendar.current
            guard
                let date = calendar.date(
                    from: DateComponents(
                        year: Int(day.year),
                        month: Int(day.month),
                        day: Int(day.day),
                        hour: time.hour,
                        minute: time.minute
                    )
                )
            else {
                preconditionFailure("the device's calendar holds \(day)")
            }
            guard
                let track = album.page.trackList.trackGroups
                    .flatMap(\.tracks).first(where: { $0.id == trackId })
            else {
                preconditionFailure("the album has no track \(trackId)")
            }
            let clock = track.durationClock
            let seconds =
                Int(clock.hours ?? 0) * 3600 + Int(clock.minutes) * 60
                + Int(clock.seconds)
            return BridgeHistoryPlay(
                id: "play-\(trackId)-\(member.member)",
                track: BridgeListedTrack(
                    trackId: trackId,
                    display: BridgeTrackDisplay(
                        title: track.title,
                        artistLine: album.album.artistLine,
                        albumId: album.album.id,
                        releaseId: album.release.id,
                        albumTitle: album.album.title,
                        coverImage: nil
                    ),
                    durationClock: clock,
                    durationMs: UInt64(seconds * 1000),
                    rating: .hidden
                ),
                startedAt: Int64(date.timeIntervalSince1970 * 1000),
                playedOn: day,
                opensDay: false,
                member: member
            )
        }

        /// The plays of `member`, or everyone's for nil, each day's first
        /// play opening its day as core sends them.
        func plays(of member: String?) -> [BridgeHistoryPlay] {
            var previous: BridgeDay?
            return
                plays
                .filter { member == nil || $0.member.member == member }
                .map { play in
                    defer { previous = play.playedOn }
                    var shown = play
                    shown.opensDay = previous != play.playedOn
                    return shown
                }
        }

        /// The count of the plays of `member` with History's menu, which marks
        /// the person shown.
        func count(of member: String?) -> BridgeListCount {
            let rows = UInt64(plays(of: member).count)
            let shown: BridgeHistoryShown
            if let member {
                guard let person = people.first(where: { $0.member == member })
                else { preconditionFailure("no person \(member) in people") }
                shown = .member(name: person.name)
            }
            else {
                shown = .everyone
            }
            return BridgeListCount(
                rows: rows,
                items: rows,
                extra: .history(
                    members: people.map {
                        BridgeHistoryMember(
                            member: $0.member,
                            name: $0.name,
                            chosen: $0.member == member
                        )
                    },
                    shown: shown
                )
            )
        }
    }

    /// History's window: every row the filter shows, owed once, then nothing.
    final class FakeHistoryView: ListViewSubscription, @unchecked Sendable {
        private let line: OwedAnswers
        private let deliveries: PullQueue<BridgeListView>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            rows: [BridgeHistoryPlay]
        ) {
            self.line = line
            deliveries = PullQueue(
                line: line,
                name: "ListViewSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            deliveries.owe(BridgeListView(start: 0, rows: .history(rows: rows)))
            super.init(noHandle: ListViewSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:rows:)")
        }

        override func next() async throws -> BridgeListView {
            try await deliveries.next()
        }

        /// The fake owes the whole list in its first value, so a move owes
        /// nothing.
        override func setVisible(first: UInt64, last: UInt64) {
            line.record("history.setVisible", "\(first), \(last)")
        }

        override func cancel() async throws { deliveries.cancel() }
    }

    /// History's count with its menu, owed once, then nothing.
    final class FakeHistoryCount: ListCountSubscription, @unchecked Sendable {
        private let values: PullQueue<BridgeListCount>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            count: BridgeListCount
        ) {
            values = PullQueue(
                line: line,
                name: "ListCountSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            values.owe(count)
            super.init(noHandle: ListCountSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:count:)")
        }

        override func next() async throws -> BridgeListCount {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
