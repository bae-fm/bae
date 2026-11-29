#if DEBUG
    import os

    /// The fixture a UI test names, which the first library this process
    /// opens is written from: a later open finds the library already holding
    /// it.
    public final class UITestFixture: Sendable {
        private let path: OSAllocatedUnfairLock<String?>

        public init(path: String?) {
            self.path = OSAllocatedUnfairLock(initialState: path)
        }

        /// The fixture's path the first time it is asked for, then `nil`.
        public func take() -> String? {
            path.withLock { path in
                defer { path = nil }
                return path
            }
        }
    }
#endif
