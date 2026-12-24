import BaeKit
import Foundation
import MacServices

// MARK: - What the table's row controls store

extension ImportMappingFlow {
    /// Store a row's edited title and artists. Core keys it by the row's own
    /// identity, so the table it lands on is the one the person was looking
    /// at. Answers whether core stored it. A cancellation has no line and
    /// nothing to report.
    @MainActor
    static func editTrack(
        key: Data,
        track: BridgeRawTrackEdit,
        services: ImportMappingServices
    ) async -> CommitAnswer {
        do {
            try await services.importer.setCandidateTrackEdit(key, track)
            return .stored
        }
        catch is CancellationError {
            return .notStored
        }
        catch {
            if let failure = DisplayError(error)?
                .rewording({
                    String(localized: "Could not change that track: \($0)")
                })
            {
                services.onError(failure)
            }
            return .notStored
        }
    }
}
