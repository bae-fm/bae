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
            let date = day.date(hour: time.hour, minute: time.minute)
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

    /// History's reads that the app opened, and the history they answer from,
    /// whose plays a test changes.
    final class FakeHistoryReads: Sendable {
        private let line: OwedAnswers
        private let history: Recorded<FakeHistory?>
        /// Why the reads of the plays and of their count answer no value, nil
        /// where they answer one.
        private let failures = Recorded<
            (plays: BridgeError?, count: BridgeError?)
        >((nil, nil))
        private let views = CallLog<(member: String?, read: FakeHistoryView)>()
        private let counts = CallLog<
            (member: String?, read: FakeHistoryCount)
        >()

        init(line: OwedAnswers, history: FakeHistory?) {
            self.line = line
            self.history = Recorded(history)
        }

        /// A read of the plays `list` names. A test that gave no history gave
        /// no list to read, so the read stops it.
        func view(of list: BridgeList, shown: BridgeRowsOnScreen)
            -> FakeHistoryView
        {
            let (history, member) = read(of: list, "listView")
            let read = FakeHistoryView(
                line: line,
                arguments: .of("\(list)"),
                shown: shown
            )
            answer(read, of: member, from: history)
            views.record((member, read))
            return read
        }

        /// A read of the count of the plays `list` names, as `view(of:)`.
        func count(of list: BridgeList) -> FakeHistoryCount {
            let (history, member) = read(of: list, "listCount")
            let read = FakeHistoryCount(
                line: line,
                arguments: .of("\(list)")
            )
            answer(read, of: member, from: history)
            counts.record((member, read))
            return read
        }

        /// Changes the history's plays to `plays`, newest first, which its
        /// open reads then owe.
        func publish(_ plays: [BridgeHistoryPlay]) {
            guard let old = history.value else {
                preconditionFailure("the test gave no history to change")
            }
            let next = FakeHistory(plays: plays, people: old.people)
            history.change { $0 = next }
            for (member, read) in views.all {
                answer(read, of: member, from: next)
            }
            for (member, read) in counts.all {
                answer(read, of: member, from: next)
            }
        }

        /// Fails the reads of the plays with `plays` and those of their count
        /// with `count`, or has them answer again where one is nil. An open
        /// read answers so only from the next `publish`.
        func fail(plays: BridgeError?, count: BridgeError?) {
            failures.change { $0 = (plays, count) }
        }

        private func answer(
            _ read: FakeHistoryView,
            of member: String?,
            from history: FakeHistory
        ) {
            if let failure = failures.value.plays {
                read.owe(failure: failure)
            }
            else {
                read.owe(rows: history.plays(of: member))
            }
        }

        private func answer(
            _ read: FakeHistoryCount,
            of member: String?,
            from history: FakeHistory
        ) {
            if let failure = failures.value.count {
                read.owe(failure: failure)
            }
            else {
                read.owe(history.count(of: member))
            }
        }

        private func read(of list: BridgeList, _ name: String)
            -> (FakeHistory, String?)
        {
            guard let history = history.value else {
                preconditionFailure(
                    "a fake core's \(name) read asked \(list), which its test gave no history"
                )
            }
            switch list {
            case .history(let member):
                line.record("\(name).history", member ?? "everyone")
                return (history, member)
            }
        }
    }

    /// History's window: every row the filter shows, or the read's failure,
    /// owed once and then again each time a test changes the plays.
    final class FakeHistoryView: ListViewSubscription, @unchecked Sendable {
        private let line: OwedAnswers
        private let deliveries: PullQueue<BridgeListView>
        private let state:
            Recorded<(rows: [BridgeHistoryPlay], window: FakeListWindow)>

        init(
            line: OwedAnswers,
            arguments: ReadArguments,
            shown: BridgeRowsOnScreen
        ) {
            self.line = line
            state = Recorded(([], FakeListWindow(pages: false, shown: shown)))
            deliveries = PullQueue(
                line: line,
                name: "ListViewSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: ListViewSubscription.NoHandle())
        }

        /// The next pull answers `rows`, once the test hands them on.
        func owe(rows: [BridgeHistoryPlay]) {
            state.change {
                $0.window.follow(from: $0.rows, to: rows)
                $0.rows = rows
                let delivery = $0.window.delivery(of: rows)
                deliveries.owe(
                    BridgeListView(
                        start: UInt64(delivery.start),
                        rows: .history(rows: delivery.rows),
                        topRowMovedBy: Int64(delivery.topRowMovedBy)
                    )
                )
            }
        }

        /// The next pull fails with `failure`, once the test hands it on.
        func owe(failure: BridgeError) {
            deliveries.owe(failure: failure)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:arguments:)")
        }

        override func next() async throws -> BridgeListView {
            try await deliveries.next()
        }

        /// The fake owes the whole list in each value, so a move owes
        /// nothing.
        override func setVisible(rows: BridgeRowsOnScreen) {
            line.record("history.setVisible", rows.recorded)
            state.change { _ = $0.window.show(rows) }
        }

        override func cancel() async throws { deliveries.cancel() }
    }

    /// History's count with its menu, or the read's failure, owed once and
    /// then again each time a test changes the plays.
    final class FakeHistoryCount: ListCountSubscription, @unchecked Sendable {
        private let values: PullQueue<BridgeListCount>

        init(line: OwedAnswers, arguments: ReadArguments) {
            values = PullQueue(
                line: line,
                name: "ListCountSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: ListCountSubscription.NoHandle())
        }

        /// The next pull answers `count`, once the test hands it on.
        func owe(_ count: BridgeListCount) {
            values.owe(count)
        }

        /// The next pull fails with `failure`, once the test hands it on.
        func owe(failure: BridgeError) {
            values.owe(failure: failure)
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:arguments:)")
        }

        override func next() async throws -> BridgeListCount {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
