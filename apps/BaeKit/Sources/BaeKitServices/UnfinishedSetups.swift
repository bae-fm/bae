import BaeKit
import Observation
import os.log

private let logger = Logger.bae("UnfinishedSetups")

/// The join or restore that this device has under way, which the welcome goes
/// on with as it first shows: a join's waiting screen, so bae goes on checking
/// for its approval, or else a restore that stopped after it recorded itself,
/// finished at once.
@MainActor
@Observable
public final class UnfinishedSetups {
    /// Why listing what is under way, or discarding an installation, failed.
    public private(set) var error: DisplayError?
    /// The library whose unfinished join or restore can't be read, which the
    /// listing failed on: the welcome offers to discard it.
    public private(set) var unreadableLibraryId: String?
    /// Whether the welcome already went on with what was under way. It does
    /// so once: Back from a join or restore that failed again shows the first
    /// screen, and the next start goes on with it.
    @ObservationIgnored
    private var looked = false

    public init() {}

    /// Look once for what is under way, and run `goOn` with it.
    public func resume(
        from setup: LibrarySetup,
        goOn: (BridgeUnfinishedSetup) -> Void
    ) async {
        guard !looked else { return }
        looked = true
        error = nil
        unreadableLibraryId = nil
        do {
            if let underWay = try await setup.unfinishedSetup() {
                goOn(underWay)
            }
        }
        catch is CancellationError {}
        catch let failure {
            let shown = logger.failure(
                "Listing what is under way failed",
                failure
            )
            if let libraryId = (failure as? BridgeError)?
                .unreadableInstallationLibraryId
            {
                unreadableLibraryId = libraryId
            }
            else {
                error = shown
            }
        }
    }

    /// Delete the unreadable unfinished join or restore of `libraryId` from
    /// this device, then look again: another may be unreadable too, and a join
    /// that can resume goes on.
    public func discard(
        _ libraryId: String,
        from setup: LibrarySetup,
        goOn: (BridgeUnfinishedSetup) -> Void
    ) async {
        do {
            try await setup.discardUnfinishedInstallation(libraryId)
        }
        catch is CancellationError {
            return
        }
        catch let failure {
            error = logger.failure(
                "Discarding the unfinished installation failed",
                failure
            )
            return
        }
        looked = false
        await resume(from: setup, goOn: goOn)
    }
}
