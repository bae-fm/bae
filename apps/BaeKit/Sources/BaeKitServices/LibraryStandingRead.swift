import BaeKit
import Observation
import os.log

private let logger = Logger.bae("LibraryStandingRead")

/// The sync status a details view reads for a library with storage.
@MainActor
@Observable
public final class LibraryStandingRead {
    public private(set) var status: SectionLoad<BridgeLibraryStanding> =
        .loading

    public init() {}

    public func load(
        _ libraryId: String,
        using readStanding:
            @Sendable (String) async throws -> BridgeLibraryStanding
    ) async {
        do {
            let result = try await readStanding(libraryId)
            try Task.checkCancellation()
            status = .loaded(result)
        }
        catch is CancellationError {}
        catch {
            guard let failure = DisplayError(error) else { return }
            logger.error(
                "Reading how \(libraryId) stands failed: \(String(reflecting: error))"
            )
            if !Task.isCancelled {
                status = .failed(failure)
            }
        }
    }
}
