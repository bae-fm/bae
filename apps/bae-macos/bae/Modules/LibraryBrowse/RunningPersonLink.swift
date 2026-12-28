import MacServices

/// The link a Link sheet runs: the task that links, and its wait on a busy
/// MusicBrainz, read until the sheet drops this.
struct RunningPersonLink {
    let wait: MusicBrainzWait
    /// `nil` where a shot shows a link that runs nothing.
    let task: Task<Void, Never>?

    @MainActor
    func cancel() {
        task?.cancel()
        wait.stop()
    }
}
