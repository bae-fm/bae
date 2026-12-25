#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// The Moving to this device line the test hands to the app.
    public final class FakeMovingToThisDeviceLine:
        MovingToThisDeviceLineSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeDownloadQueueActivity?>

        public init(line: OwedAnswers) {
            values = PullQueue(
                line: line,
                name: "MovingToThisDeviceLineSubscription",
                arguments: .nothing,
                registered: false,
                owesFirstAnswer: true
            )
            super.init(noHandle: MovingToThisDeviceLineSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeDownloadQueueActivity?
        {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
