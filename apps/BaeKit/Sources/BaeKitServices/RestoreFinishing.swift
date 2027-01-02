import BaeKit
import BaeKitStore
import Observation

/// The finishing of a restore of this device's copy of a library, which core
/// runs as the app opens the library. The code screen shows the run, and once
/// it stopped why, with the field for the person's current restore code.
@MainActor
@Observable
public final class RestoreFinishing {
    public nonisolated let libraryId: String
    /// The open that finishes the restore; nil once it stopped.
    private var loading: LibraryLoading?
    /// Why the finishing stopped; nil while it runs, and after a cancel.
    private(set) var failure: AttemptFailure?
    /// Opens the library again, which finishes the restore from what core
    /// kept.
    @ObservationIgnored
    let openAgain: @MainActor () -> Void

    /// The finishing that `loading`'s open runs.
    public init(
        libraryId: String,
        loading: LibraryLoading,
        openAgain: @escaping @MainActor () -> Void
    ) {
        self.libraryId = libraryId
        self.loading = loading
        self.openAgain = openAgain
    }

    /// The finishing that stopped with `error`, as `BridgeOpenError` says.
    public init(
        libraryId: String,
        stoppedWith error: BridgeError,
        openAgain: @escaping @MainActor () -> Void
    ) {
        self.libraryId = libraryId
        self.openAgain = openAgain
        failure = AttemptFailure(error)
    }

    /// The finishing stopped with `error`.
    public func stop(with error: BridgeError) {
        loading = nil
        failure = AttemptFailure(error)
    }

    public var isRunning: Bool { loading != nil }

    /// Where the run stands, as core says: connecting until it says
    /// otherwise.
    var state: BridgeBootstrapState? { loading?.finishing.state }

    /// The counted step the run is at.
    var steps: LatestSource<BridgeBootstrapStep>? { loading?.finishing.steps }

    func cancel() { loading?.cancel() }

    /// Drop why the finishing stopped, as the person enters a code.
    func dismissFailure() {
        if failure != nil { failure = nil }
    }
}
