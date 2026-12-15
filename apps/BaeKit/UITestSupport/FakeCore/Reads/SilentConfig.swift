#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Preferences that never change after the ones the service was built with:
    /// a pull waits until the caller cancels it.
    public final class SilentConfig: ConfigSubscription, @unchecked Sendable {
        private let values: PullQueue<BridgeConfig>

        public init(line: OwedAnswers) {
            values = PullQueue(line: line, name: "ConfigSubscription")
            super.init(noHandle: ConfigSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake core read is made by init(line:)")
        }

        public override func next() async throws -> BridgeConfig {
            try await values.next()
        }

        public override func cancel() async throws { values.cancel() }
    }
#endif
