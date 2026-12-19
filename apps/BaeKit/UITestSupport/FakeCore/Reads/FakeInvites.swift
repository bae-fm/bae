#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// This device's open invites, a list a test hands the app at a time.
    public final class FakeInvites: InvitesSubscription, @unchecked Sendable {
        public let values: PullQueue<[BridgeInviteEntry]>
        /// The invites the read handed the app last.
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

        /// Hands the app the last list without the open invite `id`, as
        /// cancelling it does in core.
        public func removeOpen(_ id: String) {
            deliver(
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

        /// Hands the app the last list without the refused invite of
        /// `operation`, as dismissing it does in core.
        public func removeRefused(_ operation: Int64) {
            deliver(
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
