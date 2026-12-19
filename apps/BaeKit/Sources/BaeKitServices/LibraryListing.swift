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

        fileprivate init(_ libraries: [BridgeLibrary]) {
            self.libraries = libraries
        }
    }

    public private(set) var read: SectionLoad<Listed> = .loading

    public init() {}

    public func load(using list: () async throws -> [BridgeLibrary]) async {
        do {
            let libraries = try await list()
            try Task.checkCancellation()
            if case .loaded(let listed) = read {
                if listed.libraries != libraries {
                    listed.libraries = libraries
                }
            }
            else {
                read = .loaded(Listed(libraries))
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
