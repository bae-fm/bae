import BaeKit
import Observation
import os.log

private let logger = Logger.bae("LibraryListing")

/// Reads this device's libraries. A successful refresh updates the existing
/// list so its rows can change without replacing the screen that shows them.
@MainActor
@Observable
public final class LibraryListing {
    @MainActor
    @Observable
    public final class Listed {
        public fileprivate(set) var libraries: [BridgeLibrary]
        /// Core's answer to whether any library is on this device.
        public fileprivate(set) var hasLibraries: Bool

        fileprivate init(_ listing: BridgeLibraryListing) {
            libraries = listing.libraries
            hasLibraries = listing.hasLibraries
        }
    }

    public private(set) var read: SectionLoad<Listed> = .loading

    public init() {}

    public func load(
        using list: () async throws -> BridgeLibraryListing
    ) async {
        do {
            let listing = try await list()
            try Task.checkCancellation()
            if case .loaded(let listed) = read {
                if listed.libraries != listing.libraries {
                    listed.libraries = listing.libraries
                }
                if listed.hasLibraries != listing.hasLibraries {
                    listed.hasLibraries = listing.hasLibraries
                }
            }
            else {
                read = .loaded(Listed(listing))
            }
        }
        catch is CancellationError {
            logger.debug("Local library discovery cancelled")
        }
        catch {
            guard let failure = DisplayError(error) else {
                logger.debug("Local library discovery cancelled")
                return
            }
            logger.error(
                "Local library discovery failed: \(String(reflecting: error))"
            )
            if !Task.isCancelled {
                read = .failed(failure)
            }
        }
    }
}
