#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One of the work page's reads, `workHead`: it shows nothing until `setId`,
    /// which owes the value the test gave for that work, and then the value
    /// again each time the test says the work changed.
    final class FakeWorkHeadRead: WorkHeadSubscription, @unchecked Sendable {
        private let line: OwedAnswers
        private let values: PullQueue<BridgeWorkHeadSnapshot>
        private let answer: @Sendable (String) throws -> BridgeWorkSummary?
        private let shown = Recorded<String?>(nil)

        init(
            line: OwedAnswers,
            answer: @escaping @Sendable (String) throws -> BridgeWorkSummary?
        ) {
            self.line = line
            self.answer = answer
            values = PullQueue(
                line: line,
                name: "WorkHeadSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            super.init(noHandle: WorkHeadSubscription.NoHandle())
        }

        required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake read is made by init(line:answer:)")
        }

        override func setId(id: String) throws {
            line.record("workHead.setId", id)
            values.reads(id)
            let snapshot = BridgeWorkHeadSnapshot(id: id, value: try answer(id))
            shown.change { shown in
                shown = id
                values.owe(snapshot)
            }
        }

        /// Owe the value of the work `id` again when the read shows it, and
        /// owe the failure when the test's answer for the work throws, as
        /// core's read delivers it.
        func changed(id: String) {
            shown.change { shown in
                guard shown == id else { return }
                values.owe(
                    Result {
                        BridgeWorkHeadSnapshot(id: id, value: try answer(id))
                    }
                )
            }
        }

        override func next() async throws -> BridgeWorkHeadSnapshot {
            try await values.next()
        }

        override func cancel() async throws { values.cancel() }
    }
#endif
