#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The people, who never change: a pull answers `people` once, or fails
    /// with `failure`, when the test gives one, and then waits until the caller
    /// cancels it.
    public final class SilentPeople: MembersViewSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeMembersView>

        public init(
            line: OwedAnswers,
            people: BridgeMembersView? = nil,
            failure: BridgeError? = nil
        ) {
            values = PullQueue(
                line: line,
                name: "MembersViewSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            if let failure {
                values.owe(failure: failure)
            }
            else if let people {
                values.owe(people)
            }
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
