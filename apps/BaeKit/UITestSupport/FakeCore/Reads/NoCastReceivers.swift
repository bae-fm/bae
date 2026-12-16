#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// A cast receiver list that lists nothing: its one pull answers that it was
    /// cancelled, which ends the screen's pulls.
    public final class NoCastReceivers: CastReceiversSubscription,
        @unchecked Sendable
    {
        public init() {
            super.init(noHandle: CastReceiversSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            super.init(unsafeFromHandle: handle)
        }

        public override func next() async throws -> [BridgeListedCastReceiver] {
            throw BridgeError.Cancelled
        }

        public override func cancel() async throws {}
    }
#endif
