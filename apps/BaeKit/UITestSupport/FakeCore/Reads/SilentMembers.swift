#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The members, who never change: a pull waits until the caller cancels it.
    public final class SilentMembers: MembersSubscription, @unchecked Sendable {
        public let values: PullQueue<BridgeMembership>

        public init(line: OwedAnswers, initial: BridgeMembership? = nil) {
            values = PullQueue(
                line: line,
                name: "MembersSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            if let initial { values.owe(initial) }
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
