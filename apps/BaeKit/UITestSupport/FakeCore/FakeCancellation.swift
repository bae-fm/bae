#if DEBUG
    import BaeKit
    import BaeKitStore

    /// The cancel the app sends a fake reset that signs in, which the fake's
    /// call waits for, with no Rust object behind it.
    public final class FakeCancellation: BridgeCancellation, @unchecked Sendable
    {
        private let sent: AsyncStream<Never>
        private let send: AsyncStream<Never>.Continuation
        private let isCancelled = Recorded(false)
        /// Whether the app cancelled.
        public var wasCancelled: Bool { isCancelled.value }

        public init() {
            (sent, send) = AsyncStream.makeStream()
            super.init(noHandle: BridgeCancellation.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake cancellation is made by init()")
        }

        public override func cancel() {
            isCancelled.change { $0 = true }
            send.finish()
        }

        /// Returns once the app cancels, or the waiting task is cancelled.
        func cancelled() async {
            for await _ in sent {}
        }
    }
#endif
