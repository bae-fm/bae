#if DEBUG
    import BaeKit
    import BaeKitStore
    import Foundation

    /// Whether the cast picker lists nothing, which nothing answers: its one pull
    /// answers that it was cancelled, which ends the screen's pulls.
    public final class NoCastPickerListsNothing:
        CastPickerListsNothingSubscription,
        @unchecked Sendable
    {
        public init() {
            super.init(noHandle: CastPickerListsNothingSubscription.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            super.init(unsafeFromHandle: handle)
        }

        public override func next() async throws -> Bool {
            throw BridgeError.Cancelled
        }

        public override func cancel() async throws {}
    }
#endif
