#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The tracks the fake queue plays from, and the app's reads of them.
    final class FakeUpcomingList: @unchecked Sendable {
        private let line: OwedAnswers
        /// The tracks after the one playing.
        var rows: [BridgeQueueEntry] = []
        /// The play that filled `rows`.
        var play: Int64 = 1
        private let views = CallLog<FakeUpcomingView>()
        private let counts = CallLog<FakeUpcomingCount>()

        init(line: OwedAnswers) {
            self.line = line
        }

        func view(
            shuffled: Bool,
            rows shown: BridgeRowsOnScreen
        ) -> FakeUpcomingView {
            line.record(
                "subscribeUpcomingView",
                "\(shuffled), \(shown.recorded)"
            )
            let read = FakeUpcomingView(
                line: line,
                arguments: .of("\(shuffled)"),
                rows: rows,
                play: play
            )
            views.record(read)
            return read
        }

        func count(shuffled: Bool) -> FakeUpcomingCount {
            line.record("subscribeUpcomingCount", "\(shuffled)")
            let read = FakeUpcomingCount(
                line: line,
                arguments: .of("\(shuffled)"),
                count: UInt64(rows.count)
            )
            counts.record(read)
            return read
        }

        func oweCount(_ count: Int) {
            for read in counts.all {
                read.owe(count: UInt64(count))
            }
        }

        func oweRows(_ owed: [BridgeQueueEntry]) {
            rows = owed
            for read in views.all { read.owe(rows: owed, play: play) }
        }

        func oweWindow(
            _ window: Range<Int>,
            of owed: [BridgeQueueEntry],
            topRowMovedBy: Int
        ) {
            rows = owed
            for read in views.all {
                read.owe(
                    window: window,
                    of: owed,
                    play: play,
                    topRowMovedBy: topRowMovedBy
                )
            }
        }

        func failRows(_ error: any Error) {
            for read in views.all { read.owe(failure: error) }
        }

        func owe(_ owed: [BridgeQueueEntry]) {
            let countChanged = rows.count != owed.count
            oweRows(owed)
            if countChanged { oweCount(owed.count) }
        }
    }
#endif
