import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation
import MacServices

/// The services the mapping pane's actions drive.
public struct ImportMappingServices {
    let importer: Importer
    /// Where a failed command's line lands, on the candidate whose pane ran
    /// it. Nothing about the table is held here — every edit is a row core
    /// stores, and the per-candidate read redraws from it.
    let importStore: ImportStore
    /// End the main pane's active field edit before a command replaces what
    /// it edits, in the candidate with this key. The field's write is asked
    /// for at the call, and the answer says whether core stored it.
    let endEditing: @MainActor (Data) async -> Task<CommitAnswer, Never>
    let previewAudio: PreviewAudio
    /// Show a candidate's document (a log, a text file, a track sheet) in the
    /// viewer: the candidate's key, the file's name, then its file id.
    let openDocument: (Data, String, String) -> Void
    /// Show the folder's images in the lightbox: the candidate's key, then
    /// the file id of the image the person clicked.
    let openImages: (Data, String) -> Void
    /// Surface a failed call to the user: a line the caller worded around
    /// core's, with core's diagnostic behind it.
    let onError: (DisplayError) -> Void

    public init(
        importer: Importer,
        importStore: ImportStore,
        endEditing:
            @escaping @MainActor (Data) async -> Task<CommitAnswer, Never>,
        previewAudio: PreviewAudio,
        openDocument: @escaping (Data, String, String) -> Void,
        openImages: @escaping (Data, String) -> Void,
        onError: @escaping (DisplayError) -> Void
    ) {
        self.importer = importer
        self.importStore = importStore
        self.endEditing = endEditing
        self.previewAudio = previewAudio
        self.openDocument = openDocument
        self.openImages = openImages
        self.onError = onError
    }
}

/// What the mapping table's controls do to a candidate.
///
/// Separate from the views so the pane's behaviour — what excluding a file
/// leaves behind, what naming a row changes, what assigning a cue to a disc
/// re-reads — is exercised without a view hierarchy.
public enum ImportMappingFlow {
    /// Move the pane as the person asked. Moving starts nothing.
    @MainActor
    public static func movePane(
        _ paneMove: PaneMove,
        forKey key: Data,
        services: ImportMappingServices
    ) {
        services.importStore.movePane(paneMove, forKey: key)
    }

    /// Show identification's results for this candidate, once core stored
    /// the focused field. Core decides what the results take: the stored
    /// verdict as it stood, picked row and all, when there is one, and a run
    /// started when there is none.
    @MainActor
    public static func identify(
        _ candidate: Candidate,
        services: ImportMappingServices
    ) {
        let key = candidate.key
        UnansweredCommand.task(counting: services.importer.unanswered) {
            guard await services.endEditing(key).value == .stored else {
                return
            }
            services.importStore.movePane(.automatic, forKey: key)
            do { try await services.importer.identifyAutomatically(key) }
            catch { services.importStore.reportFailure(error) }
        }
    }

    /// Replace the draft with what the candidate's own files say. The tags are
    /// read and applied in one command — there is no surface to review them on
    /// first, so nothing here decides whether the read is worth applying.
    @MainActor
    public static func resetToFileMetadata(
        key: Data,
        services: ImportMappingServices
    ) {
        MacImportIdentify.applyMetadata(
            importer: services.importer,
            importStore: services.importStore,
            endEditing: services.endEditing,
            key: key,
            application: .fileTags
        )
    }

    @MainActor
    public static func clearMetadata(
        key: Data,
        services: ImportMappingServices
    ) {
        replaceMetadata(key: key, services: services) {
            _ = try await services.importer.clearCandidateMetadata(key)
        }
    }

    /// Unlink the candidate from its release, a pane command: its failure is
    /// stated on the pane, from what core stored. The draft stays as it is.
    @MainActor
    public static func unlink(key: Data, services: ImportMappingServices) {
        start(key, services) {
            do {
                _ = try await services.importer.writeDraft(
                    key,
                    after: services.endEditing
                ) {
                    try await services.importer.unlinkCandidateRelease(key)
                }
            }
            catch is CancellationError {}
            catch { services.importStore.reportFailure(error) }
        }
    }

    @MainActor
    private static func replaceMetadata(
        key: Data,
        services: ImportMappingServices,
        operation: @escaping @MainActor () async throws -> Void
    ) {
        start(key, services) {
            do {
                _ = try await services.importer.writeDraft(
                    key,
                    after: services.endEditing
                ) {
                    try await operation()
                    return .done
                }
            }
            catch is CancellationError {}
            catch {
                if let failure = DisplayError(error)?
                    .rewording({
                        String(localized: "Could not save that change: \($0)")
                    })
                {
                    services.onError(failure)
                }
            }
        }
    }
}

extension ImportMappingFlow {
    @MainActor
    public static func actions(
        key: Data,
        services: ImportMappingServices
    ) -> ImportMappingActions {
        ImportMappingActions(
            sheetCaption: SheetCaptionActions(
                open: { name, fileId in
                    services.openDocument(key, name, fileId)
                },
                place: placeAction(key: key, services: services),
                bind: bindingAction(key: key, services: services),
                choices: SheetLineChoicesRead(
                    candidateKey: key,
                    open: services.importer.sheetLineChoices,
                    onShowDetails: services.onError
                )
            ),
            openImages: { fileId in services.openImages(key, fileId) },
            preview: { target in
                do {
                    try services.previewAudio.previewPlay(target)
                }
                catch {
                    if let failure = DisplayError(error) {
                        services.onError(failure)
                    }
                }
            },
            stopPreview: { services.previewAudio.previewStop() },
            editTrack: { track, change in
                await editTrack(
                    key: key,
                    track: track,
                    change: change,
                    services: services
                )
            },
            changeTasks: services.importer.draftChangeTasks(of: key)
        )
    }

    /// Begin one of the table's decisions. The user asked for it and nothing in
    /// the pane takes it back, so the work runs to completion on its own; the
    /// reads it triggers are held on the candidate, where a second pick cancels
    /// the first. The importer counts it among its unanswered commands until
    /// it ends, and among the changes to the draft of `key`.
    @MainActor
    private static func start(
        _ key: Data,
        _ services: ImportMappingServices,
        _ work: @escaping @MainActor () async -> Void
    ) {
        services.importer.draftChangeTasks(of: key)
            .start(counting: services.importer.unanswered, work)
    }

    @MainActor
    private static func bindingAction(
        key: Data,
        services: ImportMappingServices
    ) -> (String, String, String?) -> Void {
        { sheetFileId, fileReference, audioFileId in
            start(key, services) {
                await bindSheet(
                    key: key,
                    sheetFileId: sheetFileId,
                    fileReference: fileReference,
                    audioFileId: audioFileId,
                    services: services
                )
            }
        }
    }

    @MainActor
    private static func placeAction(
        key: Data,
        services: ImportMappingServices
    ) -> (String, BridgeSheetPlace) -> Void {
        { sheetFileId, place in
            start(key, services) {
                await setSheetPlace(
                    key: key,
                    sheetFileId: sheetFileId,
                    place: place,
                    services: services
                )
            }
        }
    }

    /// Name the audio `sheetFileId` describes, or clear it with `nil`.
    ///
    /// A binding changes what the folder's audio *is*: one container becomes a
    /// dozen entries. The rows the person was editing are a different set
    /// afterwards, which is why core drops their row edits with the binding.
    @MainActor
    static func bindSheet(
        key: Data,
        sheetFileId: String,
        fileReference: String,
        audioFileId: String?,
        services: ImportMappingServices
    ) async {
        do {
            let importer = services.importer
            _ = try await importer.writeDraft(key, after: services.endEditing) {
                try await importer.setSheetBinding(
                    key,
                    sheetFileId,
                    fileReference,
                    audioFileId
                )
                return .done
            }
        }
        catch is CancellationError {
            return
        }
        catch {
            // No line means a cancellation, which has nothing to report; the
            // write still did not land, so the read below is still skipped.
            if let failure = DisplayError(error)?
                .rewording({
                    String(
                        localized:
                            "Could not change what \(sheetFileId) describes: \($0)"
                    )
                })
            {
                services.onError(failure)
            }
            return
        }
    }

    /// Say which side or disc of the release a sheet's entries are on, or take
    /// them out of the tracklist. Re-shapes the tracklist exactly as a binding
    /// does.
    @MainActor
    static func setSheetPlace(
        key: Data,
        sheetFileId: String,
        place: BridgeSheetPlace,
        services: ImportMappingServices
    ) async {
        do {
            let importer = services.importer
            _ = try await importer.writeDraft(key, after: services.endEditing) {
                try await importer.setSheetPlace(key, sheetFileId, place)
                return .done
            }
        }
        catch is CancellationError {
            return
        }
        catch {
            if let failure = DisplayError(error)?
                .rewording({
                    String(
                        localized:
                            "Could not change which side or disc \(sheetFileId) is on: \($0)"
                    )
                })
            {
                services.onError(failure)
            }
            return
        }
    }
}
