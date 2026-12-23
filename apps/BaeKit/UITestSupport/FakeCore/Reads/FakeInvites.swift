#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// This device's open invites, a list a test hands the app at a time.
    public final class FakeInvites: InvitesSubscription, @unchecked Sendable {
        public let values: PullQueue<[BridgeInviteEntry]>
        /// The newest list, whether handed to the app or still owed to it.
        private let entries = Recorded<[BridgeInviteEntry]>([])

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "InvitesSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: InvitesSubscription.NoHandle())
        }

        /// The app made this read: the line numbers it.
        public func subscriptionMade() { values.made() }

        /// Hands the app `value` as the list of invites.
        public func deliver(_ value: [BridgeInviteEntry]) {
            entries.change { $0 = value }
            values.deliver(value)
        }

        /// Owes the app the last list without the open invite `id`, as
        /// cancelling it does in core. The cancel is still on its way to the
        /// app here, so a list handed on at once would race its answer.
        public func removeOpen(_ id: String) {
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
        public func removeRefused(_ operation: Int64) {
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

        /// The list changed to `value`, which the read owes the app.
        private func owe(_ value: [BridgeInviteEntry]) {
            entries.change { $0 = value }
            values.owe(value)
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        private let cancelCount = Recorded(0)
        public var cancels: Int { cancelCount.value }

        public override func next() async throws -> [BridgeInviteEntry] {
            try await values.next()
        }

        public override func cancel() async throws {
            cancelCount.change { $0 += 1 }
            values.cancel()
        }
    }
#endif
