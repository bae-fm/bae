import BaeKit
import Observation

/// The welcome's two lists: the libraries on this device, and the restore
/// codes saved in iCloud Keychain for libraries not on it. Core leaves out the
/// code of a library this device holds, so the lists change together:
/// removing a library from this device offers its code, which stays saved
/// until the person leaves the library or deletes the code.
@MainActor
@Observable
public final class WelcomeListings {
    /// Libraries on this device.
    public var localLibraries: SectionLoad<LibraryListing.Listed> {
        localListing.read
    }
    private let localListing = LibraryListing()
    /// Restore codes saved in iCloud Keychain for libraries not on this
    /// device.
    public let savedCodes = SavedRestoreCodes()

    public init() {}

    /// Read both lists.
    public func load(from setup: LibrarySetup) async {
        async let libraries: Void = loadLocalLibraries(from: setup)
        async let codes: Void = savedCodes.load(from: setup)
        _ = await (libraries, codes)
    }

    /// Remove a library that isn't open, once the person confirmed `loss`,
    /// then run `ended` and read both lists again.
    public func remove(
        closedLibrary library: BridgeLibrary,
        losing loss: RemovalLoss,
        with removals: LibraryRemovals,
        from setup: LibrarySetup,
        ended: () -> Void
    ) async {
        await removals.remove(closedLibrary: library, losing: loss).value
        ended()
        await load(from: setup)
    }

    /// Finish removing `library`, whose removal stopped partway, then run
    /// `ended` and list the libraries again.
    public func finishRemoving(
        _ library: BridgeLibrary,
        with removals: LibraryRemovals,
        from setup: LibrarySetup,
        ended: () -> Void
    ) async {
        await removals.finishRemoving(library: library).value
        ended()
        await load(from: setup)
    }

    /// Read the libraries on this device, again after a failed read.
    public func loadLocalLibraries(from setup: LibrarySetup) async {
        await localListing.load(using: setup.listLibraries)
    }
}
