#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// This device's open invites, a list a test hands the app at a time.
    public final class FakeInvites: InvitesSubscription, @unchecked Sendable {
        public let values: PullQueue<[BridgeInviteEntry]>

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
