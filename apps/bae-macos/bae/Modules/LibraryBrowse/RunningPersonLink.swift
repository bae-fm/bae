import BaeKitStore
import Observation

/// The link a Link sheet runs: the task that links, and whether it waits on a
/// busy MusicBrainz, read until the sheet drops this.
@MainActor
@Observable
final class RunningPersonLink {
    private(set) var waits: Bool
    @ObservationIgnored
    private var reading: ScreenSubscription<PulledValues<Bool>>?
    @ObservationIgnored
    private var task: Task<Void, Never>?

    /// A link that waits from the start when `waits`, as a shot shows one.
    init(waits: Bool = false) {
        self.waits = waits
    }

    /// Read from `values` whether the link waits; `onError` takes a read that
    /// failed.
    func follow(
        _ values: PulledValues<Bool>,
        onError: @escaping @MainActor (any Error) -> Void
    ) {
        reading = ScreenSubscription(
            values,
            onValue: { [weak self] waits in self?.receive(waits) },
            onError: onError
        )
    }

    /// Keep the task that links, which `cancel` cancels.
    func run(_ task: Task<Void, Never>) {
        self.task = task
    }

    func cancel() {
        task?.cancel()
        reading = nil
    }

    private func receive(_ value: Bool) {
        // A value set again would run the line though nothing changed.
        if waits != value { waits = value }
    }
}
