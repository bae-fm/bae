import BaeKit
import Foundation
import MacServices

// MARK: - What the table's row controls store

extension ImportMappingFlow {
    /// Store `change` to `track`, a row's track as the person saw it, once
    /// the draft writes asked for before it have ended. Core keys it by the
    /// row's own identity, so the table it lands on is the one the person was
    /// looking at. Answers whether core stored it. A cancellation has no line
    /// and nothing to report.
    @MainActor
    static func editTrack(
        key: Data,
        track: BridgeRawTrackEdit,
        change: BridgeTrackChange,
        services: ImportMappingServices
    ) async -> CommitAnswer {
        do {
            let importer = services.importer
            try await importer.draftWrites[key]
                .perform(
                    counting: importer.unanswered
                ) {
                    try await importer.changeCandidateTrack(
                        key,
                        track.id,
                        track.file,
                        change
                    )
                }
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
