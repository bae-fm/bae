import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import MacComponents
import SwiftUI
import os.log

private let logger = Logger.bae("StorageSetupRun")

/// A sheet's storage setup while it runs, and the person's Cancel of it.
/// Before its point of no return a cancel undoes the setup, which takes
/// effect between its steps rather than in the middle of a request, so the
/// sheet shows the cancel under way until the setup's call ends. Past that
/// point the setup finishes, and Cancel isn't offered.
@MainActor
@Observable
final class StorageSetupRun {
    enum State {
        case idle
        /// A setup runs.
        case running(StorageSetupFollowing)
        /// The person cancelled the running setup; its call ends once coven
        /// has undone what it wrote.
        case cancelling
    }

    private(set) var state: State = .idle
    /// The running setup's call; tests wait on it to end.
    @ObservationIgnored
    private(set) var task: Task<Void, Never>?

    init() {}

    var isRunning: Bool {
        if case .idle = state {
            false
        }
        else {
            true
        }
    }

    #if DEBUG
        // periphery:ignore - called by baeShots
        /// A run already running `following`, for a shot.
        init(staging following: StorageSetupFollowing) {
            state = .running(following)
        }
    #endif

    /// Whether the person cancelled the running setup, which coven is undoing.
    var isCancelling: Bool {
        if case .cancelling = state {
            true
        }
        else {
            false
        }
    }

    /// Whether Cancel can still stop the running setup: until it is past
    /// its point of no return, and not once the person has cancelled it.
    var cancelOffered: Bool {
        guard case .running(let following) = state else { return false }
        return !following.finishing
    }

    /// Run `operation` on `following`'s setup, counting the call in
    /// `commandCount`: the setup it ends in goes to `onConnected`, and a
    /// failure to `onFailed`, unless the person cancelled it or its step left. A setup that connected stays on its last step until its
    /// step leaves (`leave`): the next screen takes the step's place in the
    /// same update, so the step draws nothing more as it goes.
    func start(
        _ following: StorageSetupFollowing,
        counting commandCount: UnansweredCount?,
        operation:
            @escaping (BridgeStorageSetupRun) async throws -> BridgeStorageSetup,
        onConnected: @escaping (BridgeStorageSetup) -> Void,
        onFailed: @escaping (any Error) -> Void
    ) {
        state = .running(following)
        task = Task {
            defer { task = nil }
            let failure: any Error
            do {
                onConnected(
                    try await UnansweredCommand.run(counting: commandCount) {
                        try await operation(following.setup)
                    }
                )
                return
            }
            catch {
                failure = error
            }
            switch state {
            case .idle:
                // The step left (`leave`), so nothing shows how the call
                // ended, a cancel included.
                logger.debug(
                    "Storage setup ended after its step left: \(String(reflecting: failure))"
                )
            case .cancelling:
                state = .idle
                logger.debug(
                    "Storage setup cancelled: \(String(reflecting: failure))"
                )
            case .running:
                state = .idle
                if failure is CancellationError {
                    logger.debug("Storage setup's call dropped")
                    return
                }
                logger.error(
                    "Storage setup failed: \(String(reflecting: failure))"
                )
                onFailed(failure)
            }
        }
    }

    /// The person pressed Cancel while the setup runs. Before its point of
    /// no return coven undoes it and its call ends cancelled. A setup coven
    /// isn't running yet is dropped with its call, which cancels it. Past the
    /// point the setup finishes, and Cancel goes as it says so.
    func cancel(_ sync: Sync) {
        guard case .running = state else { return }
        switch sync.cancelStorageSetup() {
        case .undoing:
            state = .cancelling
        case .noSetup:
            state = .cancelling
            task?.cancel()
        case .finishing:
            logger.info("Cancel came past setup's point of no return")
        }
    }

    /// The step went away: dropping the setup's call cancels its setup, no
    /// setup runs, and the call's end goes to neither of `start`'s callbacks.
    func leave() {
        task?.cancel()
        state = .idle
    }
}

/// What the running setup shows above its sheet's buttons: the step it runs
/// over its bar, or the person's cancel under way. Where the setup checks a
/// folder the person chose, the check says so.
struct StorageSetupRunLine: View {
    @CountsBody(StorageSetupRunLine.self)
    private var countsBody

    let run: StorageSetupRun
    var checkedFolder: String?

    var body: some View {
        Group {
            switch run.state {
            case .idle:
                EmptyView()
            case .running(let following):
                MacProgressContainer(
                    steps: following.steps,
                    titled: { progress in
                        if let checkedFolder,
                            case .checkingLocation = progress.step
                        {
                            String(
                                localized:
                                    "Checking the folder \(checkedFolder)…",
                                comment:
                                    "Dropbox or OneDrive setup, while bae checks the folder the person chose holds nothing else; the argument is the name of that folder."
                            )
                        }
                        else {
                            progress.title
                        }
                    },
                    idle: { EmptyView() }
                )
            case .cancelling:
                MacSpinner("Cancelling…")
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .countsLayout(countsBody)
    }
}
