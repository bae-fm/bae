#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Admin changes a test hands the app at a time: a pull waits until then.
    public final class SilentAdminChanges: AdminChangesSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeAdminChanges>

        public init(line: OwedAnswers, arguments: ReadArguments) {
            values = PullQueue(
                line: line,
                name: "AdminChangesSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: AdminChangesSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeAdminChanges {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
