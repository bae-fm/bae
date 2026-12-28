import MacServices

/// The save that runs in a release editor: its wait on a busy MusicBrainz,
/// read until the save ends and drops this, and the stop that ends it as it
/// waits.
@MainActor
final class RunningReleaseSave {
    let wait = MusicBrainzWait()
    private let source: any ReleaseSaveSource

    /// Read the wait of `source`'s save; `onError` takes a read that failed.
    init(
        _ source: any ReleaseSaveSource,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        self.source = source
        wait.follow(source.waitValues(), onError: onError)
    }

    func stop() {
        source.stop()
    }
}
