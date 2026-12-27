#if DEBUG
    import BaeKit
    import BaeKitStore

    /// A bug reporter a test reads: it keeps the operation, the detail and the
    /// error's fields of each bug reported to it, in the order they came, from
    /// whatever thread found it.
    public final class RecordingBugReporter: BridgeBugReporter, Sendable {
        private struct Report: Sendable {
            let operation: String
            let detail: String
            let fields: [BridgeErrorField]
        }

        private let reported = Recorded<[Report]>([])

        public init() {}

        /// The operation of each bug reported so far.
        public var operations: [String] { reported.value.map(\.operation) }

        /// The detail of each bug reported so far.
        public var details: [String] { reported.value.map(\.detail) }

        /// The fields of each bug reported so far.
        public var fields: [[BridgeErrorField]] { reported.value.map(\.fields) }

        public func report(
            operation: String,
            detail: String,
            fields: [BridgeErrorField]
        ) {
            record(Report(operation: operation, detail: detail, fields: fields))
        }

        public func reportPanic(
            operation: String,
            detail: String,
            addresses _: [UInt64]
        ) {
            record(Report(operation: operation, detail: detail, fields: []))
        }

        private func record(_ report: Report) {
            reported.change { $0.append(report) }
        }
    }
#endif
