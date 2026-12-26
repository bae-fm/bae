#if DEBUG
    import BaeKit
    import BaeKitStore

    /// A bug reporter a test reads: it keeps the operation and the detail of
    /// each bug reported to it, in the order they came, from whatever thread
    /// found it.
    public final class RecordingBugReporter: BridgeBugReporter, Sendable {
        private let reported = Recorded<[(operation: String, detail: String)]>(
            []
        )

        public init() {}

        /// The operation of each bug reported so far.
        public var operations: [String] { reported.value.map(\.operation) }

        /// The detail of each bug reported so far.
        public var details: [String] { reported.value.map(\.detail) }

        public func report(
            operation: String,
            detail: String,
            fields _: [BridgeErrorField]
        ) {
            record(operation, detail)
        }

        public func reportPanic(
            operation: String,
            detail: String,
            addresses _: [UInt64]
        ) {
            record(operation, detail)
        }

        private func record(_ operation: String, _ detail: String) {
            reported.change { $0.append((operation, detail)) }
        }
    }
#endif
