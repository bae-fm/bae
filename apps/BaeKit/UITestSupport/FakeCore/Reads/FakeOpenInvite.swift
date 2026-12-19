#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// One open invite or none, as a test hands it to the app.
    public final class FakeOpenInvite: OpenInviteSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeInvite?>

        public init(line: OwedAnswers, arguments: ReadArguments) {
            values = PullQueue(
                line: line,
                name: "OpenInviteSubscription",
                arguments: arguments,
                owesFirstAnswer: true
            )
            super.init(noHandle: OpenInviteSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeInvite? {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
