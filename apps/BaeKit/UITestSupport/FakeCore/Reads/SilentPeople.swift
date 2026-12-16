#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The people, who never change: a pull waits until the caller cancels it.
    public final class SilentPeople: MembersViewSubscription,
        @unchecked Sendable
    {
        private let values: PullQueue<BridgeMembersView>

        public init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "MembersViewSubscription")
            super.init(noHandle: MembersViewSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeMembersView {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
