#if DEBUG
    /// The one way an interaction test on the fake core counts the work of the
    /// views: the fake answers one turn at a time, so the interaction counts
    /// the same work on every run, and the test fails when its app loses
    /// activation during the count (spec 11.5).
    @MainActor
    public enum FakeCountedInteraction {
        /// Makes the app active, starts the watch for the loss of activation and
        /// the count (`start`), runs `body`, which performs the interaction and
        /// waits for the app to settle, and returns what it returns. Throws when
        /// the app lost activation while `body` ran.
        public static func run<Result>(
            _ interaction: String,
            watching makeWatch: () async throws -> some ActivationWatch,
            start: () -> Void,
            _ body: () async throws -> Result
        ) async throws -> Result {
            let watch = try await makeWatch()
            defer { watch.stop() }
            start()
            let result = try await body()
            try watch.requireKept(during: interaction)
            return result
        }
    }
#endif
