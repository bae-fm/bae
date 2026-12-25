import BaeKit
import BaeKitStore
import Foundation
import MacServices
import os.log

private let logger = Logger.bae("MacImportIdentify")

extension MacImportIdentify {
    // MARK: - Applying metadata

    /// Apply one metadata source. The source browser stays where it is until
    /// core holds the draft this read produces; the pick then puts the draft
    /// back in the metadata slot, whatever is being looked at by then.
    @MainActor
    static func applyMetadata(
        importer: Importer,
        importStore: ImportStore,
        endEditing: @escaping @MainActor () async -> CommitAnswer,
        key: Data,
        application: MetadataApplication
    ) {
        let apply: (any CatalogApplySource)? =
            switch application {
            case .pick: importer.catalogApply()
            case .fileTags: nil
            }
        guard
            let session = importStore.beginMetadataApplication(
                key: key,
                application: application,
                apply: apply
            )
        else {
            logger.debug(
                "Metadata application ignored for missing key: \(bridgeCandidateKeyText(candidateKey: key))"
            )
            return
        }

        let command: @MainActor () async -> Void = { [weak session] in
            guard await endEditing() == .stored else {
                guard let session else { return }
                importStore.metadataApplicationFailed(
                    key: key,
                    session: session,
                    error: nil
                )
                return
            }
            let result: Result<BridgePaneOutcome, Error>
            do {
                result = .success(
                    try await pick(
                        application,
                        key: key,
                        apply: apply?.bridgeApply,
                        importer: importer
                    )
                )
            }
            catch { result = .failure(error) }
            guard let session else { return }
            settle(
                result,
                application: application,
                key: key,
                session: session,
                importStore: importStore
            )
        }
        // The files' metadata takes a turn among the pane's commands, which
        // Import waits for. A catalog's release is read over the network,
        // and Import waits for no such read.
        let task =
            switch application {
            case .pick:
                UnansweredCommand.task(counting: importer.unanswered, command)
            case .fileTags:
                importer.draftCommands.enqueue(
                    counting: importer.unanswered,
                    command
                )
            }
        session.install(task)
    }

    /// Run the pick in core. Core writes each network read the pick waits
    /// on to `apply`'s row while the read runs.
    @MainActor
    private static func pick(
        _ application: MetadataApplication,
        key: Data,
        apply: BridgeCatalogApply?,
        importer: Importer
    ) async throws -> BridgePaneOutcome {
        switch application {
        case .pick(let link):
            try await importer.applyCandidateExternalMetadata(
                key,
                link: link,
                apply: apply
            )
        case .fileTags:
            try await importer.draftWrites.perform(
                counting: importer.unanswered,
                refusal: .failed
            ) {
                try await importer.applyCandidateFileMetadata(key)
            }
        }
    }

    /// End the pick as it came out. A pane command's failure is stated on the
    /// pane from what core stored; a catalog release that failed to load, or
    /// that core refused for its track count, says so on its own row; any
    /// other failure is told to the person.
    @MainActor
    private static func settle(
        _ result: Result<BridgePaneOutcome, Error>,
        application: MetadataApplication,
        key: Data,
        session: CandidateMetadataApplicationSession,
        importStore: ImportStore
    ) {
        switch result {
        case .success(.done):
            importStore.metadataApplicationSucceeded(key: key, session: session)
        case .success(.failed):
            importStore.metadataApplicationFailed(
                key: key,
                session: session,
                error: nil
            )
        case .failure(is CancellationError):
            logger.debug(
                "Metadata application cancelled for key: \(bridgeCandidateKeyText(candidateKey: key))"
            )
            importStore.metadataApplicationFailed(
                key: key,
                session: session,
                error: nil
            )
        case .failure(let error):
            logger.error(
                "Metadata application failed: \(String(reflecting: error))"
            )
            if case .pick = application {
                importStore.metadataApplicationFailed(
                    key: key,
                    session: session,
                    error: metadataApplicationError(error)
                )
                return
            }
            importStore.metadataApplicationFailed(
                key: key,
                session: session,
                error: nil
            )
            importStore.reportFailure(error)
        }
    }

    /// A catalog release that failed to load, or that core refused because
    /// it lists another number of tracks than the folder holds, as its row
    /// says it. The detail under the line is the one core says to show.
    private static func metadataApplicationError(_ error: Error)
        -> DisplayError?
    {
        guard let displayed = DisplayError(error) else { return nil }
        if case BridgeError.Diagnostic(let category, _) = error,
            case .metadataTrackCount = category
        {
            return displayed
        }
        return displayed.rewording {
            String(localized: "Failed to load release details: \($0)")
        }
    }
}
