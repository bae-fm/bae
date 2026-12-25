#if DEBUG
    import BaeKit
    import BaeKitStore

    /// A bug reporter a test reads: it keeps the operation of each bug reported
    /// to it, in the order they came, from whatever thread found it.
    public final class RecordingBugReporter: BridgeBugReporter, Sendable {
        private let reported = Recorded<[String]>([])

        public init() {}

        /// The operation of each bug reported so far.
        public var operations: [String] { reported.value }

        public func report(operation: String, detail _: String) {
            reported.change { $0.append(operation) }
        }

        public func reportPanic(
            operation: String,
            detail: String,
            addresses _: [UInt64]
        ) {
            report(operation: operation, detail: detail)
        }
    }
#endif
