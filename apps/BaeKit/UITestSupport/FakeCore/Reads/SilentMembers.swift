#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The members, who never change: a pull waits until the caller cancels it.
    public final class SilentMembers: MembersSubscription, @unchecked Sendable {
        private let values: PullQueue<BridgeMembership>

        public init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "MembersSubscription")
            super.init(noHandle: MembersSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeMembership {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
