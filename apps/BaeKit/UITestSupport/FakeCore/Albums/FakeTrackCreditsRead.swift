#if DEBUG
    import BaeKit
    import BaeKitStore

    final class FakeTrackCreditsRead: TrackCreditsSubscription,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeTrackCreditsSnapshot>
        private let answer: @Sendable (String) throws -> BridgeTrackCredits?
        private let requested = Recorded<String?>(nil)

        init(
            line: OwedAnswers,
            answer:
                @escaping @Sendable (String) throws -> BridgeTrackCredits?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "TrackCreditsSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: TrackCreditsSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake credits read is made by init(line:answer:)"
            )
        }

        override func setId(id: String) throws {
            line.record("trackCredits.setId", id)
            requested.change { $0 = id }
            values.reads(id)
            owe(id)
        }

        func changed() {
            if let id = requested.value { owe(id) }
        }

        private func owe(_ id: String) {
            values.owe(
                Result {
                    BridgeTrackCreditsSnapshot(id: id, value: try answer(id))
                }
            )
        }

        override func next() async throws -> BridgeTrackCreditsSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
