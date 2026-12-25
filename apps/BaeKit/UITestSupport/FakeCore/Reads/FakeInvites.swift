#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// This device's open invites, a list a test hands the app at a time, to
    /// each read of it the app has made.
    final class FakeInvites: Sendable {
        private let line: OwedAnswers
        private let reads = CallLog<FakeInvitesRead>()
        /// The newest list, whether handed to the app or still owed to it.
        private let entries = Recorded<[BridgeInviteEntry]>([])
        private let cancelCount = Recorded(0)

        init(line: OwedAnswers) {
            self.line = line
        }

        /// How many times a read of the list has been ended.
        var cancels: Int { cancelCount.value }

        /// A new read of the list, as each of core's subscriptions is.
        func subscribe() -> FakeInvitesRead {
            let read = FakeInvitesRead(line: line, cancelCount: cancelCount)
            reads.record(read)
            return read
        }

        /// Hands the app `value` as the list of invites.
        func deliver(_ value: [BridgeInviteEntry]) {
            entries.change { $0 = value }
            for read in reads.all { read.values.deliver(value) }
        }

        /// Owes the app the last list without the open invite `id`, as
        /// cancelling it does in core. The cancel is still on its way to the
        /// app here, so a list handed on at once would race its answer.
        func removeOpen(_ id: String) {
            owe(
                entries.value.filter { entry in
                    if case .open(let open) = entry {
                        open.id != id
                    }
                    else {
                        true
                    }
                }
            )
        }

        /// Owes the app the last list without the refused invite of
        /// `operation`, as dismissing it does in core. The dismissal is still
        /// on its way to the app here, so a list handed on at once would race
        /// its answer.
        func removeRefused(_ operation: Int64) {
            owe(
                entries.value.filter { entry in
                    if case .refused(let refused) = entry {
                        refused.operation != operation
                    }
                    else {
                        true
                    }
                }
            )
        }

        /// The list changed to `value`, which each read owes the app.
        private func owe(_ value: [BridgeInviteEntry]) {
            entries.change { $0 = value }
            for read in reads.all { read.values.owe(value) }
        }
    }

    /// One read of the invites.
    public final class FakeInvitesRead: InvitesSubscription,
        @unchecked Sendable
    {
        let values: PullQueue<[BridgeInviteEntry]>
        private let cancelCount: Recorded<Int>

        init(line: OwedAnswers, cancelCount: Recorded<Int>) {
            values = PullQueue(
                line: line,
                name: "InvitesSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            self.cancelCount = cancelCount
            super.init(noHandle: InvitesSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> [BridgeInviteEntry] {
            try await values.next()
        }

        public override func cancel() async throws {
            cancelCount.change { $0 += 1 }
            values.cancel()
        }
    }
#endif
