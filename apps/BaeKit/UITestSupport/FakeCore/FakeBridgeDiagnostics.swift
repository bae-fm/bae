#if DEBUG && os(macOS)
    import BaeKit
    import BaeKitStore

    /// A `BridgeDiagnostics` with no core object behind it: it drops each
    /// event, as a sink that sends nothing does, and records each flush in the
    /// line's log. The bridge gives a flush to the desktop apps alone.
    public final class FakeBridgeDiagnostics: BridgeDiagnostics,
        @unchecked Sendable
    {
        private let line: OwedAnswers
        /// What a flush throws, when a test sets it.
        public let flushError = Recorded<BridgeError?>(nil)

        public init(line: OwedAnswers) {
            self.line = line
            super.init(noHandle: BridgeDiagnostics.NoHandle())
        }

        public required init(unsafeFromHandle handle: UInt64) {
            preconditionFailure("a fake diagnostics is made by init(line:)")
        }

        public override func event(event _: BridgeTelemetryEvent) {}

        public override func flushTelemetry() throws {
            line.record("flushTelemetry")
            if let error = flushError.value { throw error }
        }
    }
#endif
