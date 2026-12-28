import BaeKitStore
import MacServices
import Observation

/// The save that runs in a release editor: whether it waits on a busy
/// MusicBrainz, read until the save ends and drops this, and the stop that
/// ends it as it waits.
@MainActor
@Observable
final class RunningReleaseSave {
    private(set) var waits = false
    private let source: any ReleaseSaveSource
    @ObservationIgnored
    private var reading: ScreenSubscription<PulledValues<Bool>>?

    /// Read the wait of `source`'s save; `onError` takes a read that failed.
    init(
        _ source: any ReleaseSaveSource,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        self.source = source
        reading = ScreenSubscription(
            source.waitValues(),
            onValue: { [weak self] waits in self?.receive(waits) },
            onError: onError
        )
    }

    func stop() {
        source.stop()
    }

    private func receive(_ value: Bool) {
        // A value set again would run the row though nothing changed.
        if waits != value { waits = value }
    }
}
