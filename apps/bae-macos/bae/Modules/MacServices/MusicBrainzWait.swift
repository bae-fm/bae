import BaeKitStore
import Observation

/// Whether a piece of work waits on a busy MusicBrainz, now and as it changes,
/// until it is stopped or dropped.
@MainActor
@Observable
public final class MusicBrainzWait {
    public private(set) var waits: Bool
    @ObservationIgnored
    private var reading: ScreenSubscription<PulledValues<Bool>>?

    /// A wait that stands at `waits`, as a shot shows one, until it follows a
    /// read.
    public init(waits: Bool = false) {
        self.waits = waits
    }

    /// Read from `values` whether the work waits; `onError` takes a read that
    /// failed.
    public func follow(
        _ values: PulledValues<Bool>,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        reading = ScreenSubscription(
            values,
            onValue: { [weak self] waits in self?.receive(waits) },
            onError: onError
        )
    }

    /// Read no more.
    public func stop() {
        reading = nil
    }

    private func receive(_ value: Bool) {
        // A value set again would run the views that read it though nothing
        // changed.
        if waits != value { waits = value }
    }
}
