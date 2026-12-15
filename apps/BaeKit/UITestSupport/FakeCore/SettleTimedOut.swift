#if DEBUG
    /// What a hosted test failed to wait for: the app did not settle in time.
    public struct SettleTimedOut: Error, CustomStringConvertible {
        public let what: String
        public let seconds: Double
        public let busy: String

        public init(what: String, seconds: Double, busy: String) {
            self.what = what
            self.seconds = seconds
            self.busy = busy
        }

        public var description: String {
            "waited \(seconds) s for \(what); at the end, \(busy)"
        }
    }
#endif
