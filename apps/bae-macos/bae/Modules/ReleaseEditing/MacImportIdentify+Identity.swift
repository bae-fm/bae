import BaeKit
import BaeKitStore
import Foundation
import MacServices
import os.log

private let logger = Logger.bae("MacImportIdentify")

/// What one metadata application makes the draft from: a picked release,
/// which the candidate is then linked to; the files' own tags, which leave the
/// link as it is; the folder's own draft, kept over what its lookup offered;
/// or the album that the offered pressings share, the pressing unknown.
enum MetadataApplication: Sendable {
    case pick(BridgePressingLink)
    case fileTags
    case keepOwnDraft
    case linkSharedAlbum
}

extension MacImportIdentify {
    // MARK: - Applying metadata

    /// Make one metadata pick. The source browser stays where it is until
    /// core holds the draft the pick produces; the pick then puts the draft
    /// back in the metadata slot, whatever is being looked at by then.
    @MainActor
    static func applyMetadata(
        importer: Importer,
        importStore: ImportStore,
        endEditing:
            @escaping @MainActor (Data) async -> Task<CommitAnswer, Never>,
        key: Data,
        application: MetadataApplication
    ) {
        let pick: LoadingPick? =
            switch application {
            case .pick(let link):
                LoadingPick(
                    pressing: link.record,
                    apply: importer.catalogApply()
                )
            case .fileTags, .keepOwnDraft, .linkSharedAlbum: nil
            }
        guard
            let session = importStore.beginMetadataApplication(
                key: key,
                pick: pick
            )
        else {
            logger.debug(
                "Metadata application ignored for missing key: \(bridgeCandidateKeyText(candidateKey: key))"
            )
            return
        }

        let waits = session.waits
        let call = coreCall(
            application,
            key: key,
            apply: pick?.apply?.bridgeApply,
            importer: importer
        )
        let task = importer.draftChangeTasks(of: key)
            .start(
                counting: importer.unanswered
            ) {
                [weak session] in
                let result: Result<BridgePaneOutcome?, Error>
                do {
                    // As the candidate's next draft write. It answers nil when
                    // core refused the pane's text or an earlier write, and
                    // the pick did not run.
                    result = .success(
                        try await importer.writeDraft(key, after: endEditing) {
                            try await waits.answer(
                                counting: importer.unanswered,
                                to: call
                            )
                        }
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
        session.install(task)
    }

    /// The call that runs the pick in core. Core writes each network read
    /// the pick waits on to `apply`'s row while the read runs.
    private static func coreCall(
        _ application: MetadataApplication,
        key: Data,
        apply: BridgeCatalogApply?,
        importer: Importer
    ) -> @MainActor () async throws -> BridgePaneOutcome {
        {
            switch application {
            case .pick(let link):
                try await importer.applyCandidateExternalMetadata(
                    key,
                    link: link,
                    apply: apply
                )
            case .fileTags:
                try await importer.applyCandidateFileMetadata(key)
            case .keepOwnDraft:
                try await importer.keepCandidateDraft(key)
            case .linkSharedAlbum:
                try await importer.linkCandidateSharedAlbum(key)
            }
        }
    }

    /// End the pick as it came out. A pane command's failure is stated on the
    /// pane from what core stored; a catalog release that failed to load, or
    /// that core refused for its track count, says so on its own row; any
    /// other failure is told to the person.
    @MainActor
    private static func settle(
        _ result: Result<BridgePaneOutcome?, Error>,
        application: MetadataApplication,
        key: Data,
        session: CandidateMetadataApplicationSession,
        importStore: ImportStore
    ) {
        switch result {
        case .success(.done):
            importStore.metadataApplicationSucceeded(key: key, session: session)
        case .success(.failed), .success(nil):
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
        if case BridgeError.Diagnostic(let category, _, _) = error,
            case .metadataTrackCount = category
        {
            return displayed
        }
        return displayed.rewording {
            String(localized: "Failed to load release details: \($0)")
        }
    }
}
