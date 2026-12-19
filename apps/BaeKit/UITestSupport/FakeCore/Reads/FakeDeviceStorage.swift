#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// What this device keeps for the library, which owes the storage its test
    /// gave and each later one the test hands on.
    public final class FakeDeviceStorage: DeviceStorageSubscription,
        @unchecked Sendable
    {
        public let values: PullQueue<BridgeDeviceStorage>

        public init(line: OwedAnswers, storage: BridgeDeviceStorage?) {
            values = PullQueue(
                line: line,
                name: "DeviceStorageSubscription",
                arguments: .nothing,
                owesFirstAnswer: true
            )
            if let storage { values.owe(storage) }
            super.init(noHandle: DeviceStorageSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure(
                "a fake core read is made by init(line:storage:)"
            )
        }

        public override func next() async throws -> BridgeDeviceStorage {
            try await values.next()
        }

        public override func cancel() async throws {
            try await values.cancelWhenHandedOn()
        }
    }
#endif
