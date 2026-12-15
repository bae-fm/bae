#if DEBUG
    /// A platform's watch for the loss of the app's activation during a count.
    @MainActor
    public protocol ActivationWatch {
        /// Stops watching.
        func stop()

        /// Throws `ActivationLost` when the app lost activation, or was inactive
        /// when the watch began, while `interaction` counted.
        func requireKept(during interaction: String) throws
    }
#endif
