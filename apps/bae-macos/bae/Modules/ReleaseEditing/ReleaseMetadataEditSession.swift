import BaeKit
import BaeKitConcurrency
import BaeKitServices
import BaeKitStore
import Foundation
import MacComponents
import MacServices
import Observation
import os.log

private let logger = Logger.bae("ReleaseMetadataEditSession")

/// What the form a release editor holds does. Every editor holds its own,
/// so two editors on one release never share an edit, an apply or a pick,
/// and an editor that closes drops its form, writing nothing to the release.
/// Each change replaces the form and points the reads of the editor's parts at
/// it; an apply, a save and a Cancel return once core has answered. Each command
/// that can change the form's values returns them, which the editor draws, and
/// `formDelivered` returns once the editor's parts show the form.
struct ReleaseEditFormCommands: Sendable {
    let setField:
        @Sendable (BridgeCandidateEditField, String) async throws ->
            BridgeRawReleaseEdit
    let changeLabels:
        @Sendable ([BridgeLabelChange]) async throws -> BridgeRawReleaseEdit
    let changeBarcodes:
        @Sendable ([BridgeBarcodeChange]) async throws -> BridgeRawReleaseEdit
    let setPressingFact:
        @Sendable (BridgePressingFactEdit) async throws -> BridgeRawReleaseEdit
    let editAlbumPeople:
        @Sendable (BridgeCreditsEdit) async throws -> BridgeRawReleaseEdit
    /// Make a change to one track row, by its id.
    let changeTrack:
        @Sendable (String, BridgeTrackChange) async throws
            -> BridgeRawReleaseEdit
    /// Apply a catalog release to the form, each network read it waits on
    /// written to the apply's stream; its every value replaces the form's,
    /// held until the save.
    let apply:
        @Sendable (BridgePressingLink, BridgeCatalogApply?) async throws ->
            BridgeRawReleaseEdit
    /// Replace the form's values with what the release's audio files and
    /// CUE sheets on this device say, held until the save.
    let applyFileTags: @Sendable () async throws -> BridgeRawReleaseEdit
    /// Clear the form's metadata, keeping its tracks' places and records,
    /// held until the save.
    let clear: @Sendable () async throws -> BridgeRawReleaseEdit
    /// Drop the form's catalog records: a save writes the release with
    /// none.
    let unlink: @Sendable () async throws -> Void
    /// Record what the person picked for the album a save files the release
    /// under.
    let setAlbum: @Sendable (BridgeAlbumPick) async throws -> Void
    /// Record the side, disc or Ignored choice for a CUE sheet.
    let setSheetPlace: @Sendable (String, BridgeSheetPlace) async throws -> Void
    /// Record the audio file the person picked for a CUE sheet's FILE line:
    /// the sheet's file id, the line's text and the audio file's id. A save
    /// reads the file and binds the line to it.
    let setSheetFile: @Sendable (String, String, String?) async throws -> Void
    /// What the form answers on its own, as its last command left it.
    let facts: @Sendable () async -> ReleaseFormFacts
    /// Returns once the editor has taken what each part shows of the form
    /// held now.
    let formDelivered: @Sendable () async throws -> Void
    /// Discard every change: the editor opens its form again on the release
    /// as the library holds it now.
    let cancel: @Sendable () async throws -> BridgeRawReleaseEdit
    /// Save the form, and hold the form opened on what the save wrote; the
    /// first argument says whether the person accepted the loss of the track
    /// data the save deletes. Core refuses the save, and writes nothing, when
    /// the release changed after the form opened on it, and when the save
    /// deletes track data the person did not accept. While the save waits on a
    /// busy MusicBrainz, core says so through the second argument, the save's
    /// object, which can stop it.
    let save:
        @Sendable (Bool, BridgeReleaseSave?) async throws -> SavedReleaseEdit
}

/// What a release editor's save returns: the album the release is on after
/// the save, and the values of the form opened on what the save wrote.
struct SavedReleaseEdit: Sendable {
    let albumId: String
    let values: BridgeRawReleaseEdit
}

/// A form an editor just opened on a release: its values, what it answers on
/// its own, the reads of the parts the editor shows beside it, and the
/// commands the form takes.
public struct OpenedReleaseEdit: Sendable {
    /// The values of the form as it opened.
    let values: BridgeRawReleaseEdit
    /// What the form answers on its own as it opened.
    let facts: ReleaseFormFacts
    /// Each part at once, then after each change of the form and each write
    /// that changes what the part shows.
    let parts: ReleaseEditPartReads
    let form: ReleaseEditFormCommands
    /// Where the editor's commands, such as its changes of the form, count
    /// until they end, as its parts' reads do.
    var unanswered: UnansweredCount?
}

/// What a release editor asks core to do beyond its form, each by release
/// id.
public struct ReleaseEditCommands {
    /// Open a form of the editor's own: the release as the library holds
    /// it, with nothing edited, applied or picked.
    let open: @Sendable (String) async throws -> OpenedReleaseEdit
    /// Follows the library albums a text finds, for the album picker.
    let albumSearch: AlbumSearchOpener
    /// A new apply of a catalog release; `nil` where no bridge is behind the
    /// editor.
    let catalogApply: @Sendable () -> (any CatalogApplySource)?
    /// A new save of a form; `nil` where no bridge is behind the editor.
    let releaseSave: @Sendable () -> (any ReleaseSaveSource)?
}

/// One release editor's working state, behind the one release editor in the
/// Library sheet and the import pane of an imported folder: the form it
/// holds, through its commands, the values of that form, which the editor
/// draws, what the form answers on its own, and each part the editor shows
/// beside it, as the part's read sent it last. Every change makes a new form
/// as the person makes it, one after another in the order the person made
/// them. A part's read sends a new value whenever the form changes what the
/// part shows or a write changes what the part shows of the library, such as
/// when someone merges an artist, renames the album or picks a cover.
@MainActor
@Observable
public final class ReleaseMetadataEditSession {
    private enum Operation {
        /// Saving the form; `nil` where no bridge is behind the editor to
        /// say whether the save waits.
        case saving(RunningReleaseSave?)
        case cancelling
        case pickingAlbum
        case pickingSheetPlace
        case pickingSheetFile
        case readingFileTags
        case clearing
        case unlinking
        /// Applying a catalog release. The editor's step line shows the
        /// network read the apply waits on; `nil` when no apply runs.
        case applying((any CatalogApplySource)?)
    }

    public let releaseId: String
    /// The values of the form the editor holds, as its last command left
    /// them.
    private(set) var values: BridgeRawReleaseEdit
    /// What the form answers on its own, as its last command left it.
    private(set) var facts: ReleaseFormFacts
    /// What the head's read sent last, one property for each part, so that a
    /// change of one runs no view that reads another: the release's cover,
    /// the summary of its audio, its catalog records and the page its Discogs
    /// data notice opens.
    private(set) var cover: BridgeImageRef?
    private(set) var sourceAudio: BridgeSourceAudioSummary?
    private(set) var records: [BridgeReleaseRecord]?
    private(set) var discogsPage: URL?
    private(set) var albumArtists: BridgeArtistField?
    private(set) var tracks: [BridgeTrackTableSide]?
    private(set) var files: [BridgeMappingFileRow]?
    private(set) var images: [BridgeReleaseImage]?
    private(set) var filedAlbum: BridgeDraftAlbum?
    /// The audio files a save reads first, as their read sent them last.
    private(set) var filesToRead: [String]?
    /// The parts whose reads have sent a value; the editor shows nothing
    /// until every part has one.
    private var delivered: Set<ReleaseEditPart> = []
    /// Core refused a save because it deletes track data, and the editor asks
    /// the person whether to save anyway.
    var asksToDeleteTrackData = false
    /// The form's release is gone from the library, so the editor has
    /// nothing to edit and closes.
    public private(set) var releaseGone = false
    let editingCommands = EditingCommitCommands()

    private var operation: Operation?
    private(set) var failure: DisplayError?

    private let commands: ReleaseEditCommands
    /// The form this editor holds, for as long as the editor is open.
    private let form: ReleaseEditFormCommands
    /// Where the editor's commands count until they end.
    let unanswered: UnansweredCount?
    @ObservationIgnored
    private var following: ReleaseEditFollowing?
    /// Runs the operation that a button of the editor started.
    @ObservationIgnored
    private let operationRun = CancellableTaskSlot()
    private var operationSerial = 0
    /// The changes made to the form, which takes them in the order they were
    /// made.
    private let changes = SerialCommands()
    /// The changes to the lists of the pressing, one at a time. Each sends its
    /// list to the form through `changes`.
    private let listWrites = SerialCommands()

    public init(
        releaseId: String,
        opened: OpenedReleaseEdit,
        commands: ReleaseEditCommands
    ) {
        self.releaseId = releaseId
        values = opened.values
        facts = opened.facts
        form = opened.form
        self.commands = commands
        unanswered = opened.unanswered
        following = opened.parts.follow(
            onValue: { [weak self] value in self?.receive(value) },
            onError: { [weak self] error in self?.failure = DisplayError(error)
            }
        )
    }

    /// Whether every part has its first value, so the editor can show.
    var isLoaded: Bool {
        delivered.count == ReleaseEditPart.allCases.count
    }

    /// Hold the value a part's read sent.
    private func receive(_ value: ReleaseEditPartValue) {
        // An insert of a part already delivered still tells observers that
        // `delivered` changed, which would run the whole editor's body for
        // each later value of a part.
        if !delivered.contains(value.part) {
            delivered.insert(value.part)
        }
        switch value {
        case .head(let head):
            if let head {
                cover = head.cover
                sourceAudio = head.sourceAudio
                records = head.records
                discogsPage = head.discogsPage
            }
            else {
                releaseGone = true
            }
        case .albumArtists(let field): albumArtists = field
        case .tracks(let sides): tracks = sides
        case .files(let rows): files = rows
        case .images(let list): images = list
        case .filedAlbum(let album): filedAlbum = album
        case .filesToRead(let names): filesToRead = names
        }
    }

    /// What the album row does: pick a library album or a new album, or
    /// leave it to the release's records, and find albums to pick.
    var albumActions: DraftAlbumActions {
        DraftAlbumActions(
            pick: { [weak self] pick in self?.pickAlbum(pick) },
            search: commands.albumSearch
        )
    }

    /// Save the form; the editor then holds the form opened on what the
    /// save wrote. `onSuccess` receives the album the release is on after
    /// the save. Core refuses the save, and writes nothing, when another
    /// editor or device changed the release after this form opened; Cancel
    /// opens it as it is now. Core also refuses it when the save deletes
    /// track data and `acceptingTrackDataLoss` is false: the editor then asks
    /// the person (`asksToDeleteTrackData`) and saves again accepting.
    ///
    /// The save first stores the text of the field with the focus, and saves
    /// nothing when the form does not take it.
    ///
    /// The save runs on after the editor closes. `onSuccess` runs only while
    /// `presence` still presents the editor, and `uiStore`'s alert shows why
    /// a save failed once the editor has closed. `stopSave` ends a save that
    /// waits on a busy MusicBrainz, which writes nothing.
    func save(
        acceptingTrackDataLoss: Bool = false,
        presence: ScreenPresence,
        uiStore: UiStore,
        onSuccess: @escaping @MainActor @Sendable (String) -> Void
    ) {
        let source = commands.releaseSave()
        let running = source.map { source in
            RunningReleaseSave(source) { [weak self] error in
                self?.failure = DisplayError(error)
            }
        }
        let serial = begin(.saving(running))
        failure = nil
        UnansweredCommand.task(counting: unanswered) { [self] in
            guard await editingCommands.commitActiveEdits() == .stored else {
                finish(serial)
                // The field's write states why under the action row, so only
                // a closed editor has anything left to show.
                if let failure = failure?
                    .rewording({ String(localized: "Save failed: \($0)") })
                {
                    presence.show(failure, orAlertIn: uiStore) { _ in }
                }
                return
            }
            do {
                let saved = try await serially(
                    applying: { self.values = $0.values }
                ) { [form] in
                    try await form.save(
                        acceptingTrackDataLoss,
                        source?.bridgeSave
                    )
                }
                finish(serial)
                if presence.isPresented {
                    onSuccess(saved.albumId)
                }
            }
            catch BridgeError.Diagnostic(.trackDataWouldBeLost, _, _)
            where presence.isPresented {
                finish(serial)
                asksToDeleteTrackData = true
            }
            catch {
                finish(serial)
                // The person stopped the save as it waited, or the library
                // closed under it: there is no failure to show.
                guard let shown = DisplayError(error) else {
                    logger.debug(
                        "The release save ended: \(String(reflecting: error))"
                    )
                    return
                }
                logger.error(
                    "Saving the release failed: \(String(reflecting: error))"
                )
                presence.show(
                    shown.rewording {
                        String(localized: "Save failed: \($0)")
                    },
                    orAlertIn: uiStore
                ) {
                    self.failure = $0
                }
            }
        }
    }

    /// Discard every change: the editor opens its form again on the release
    /// as the library holds it.
    func cancelChanges() {
        replaceValues(.cancelling) { [self] form in
            let values = try await form.cancel()
            // The discarded edits' failures no longer apply.
            failure = nil
            return values
        }
    }

    /// Record what the person picked for the album a save files the release
    /// under.
    func pickAlbum(_ pick: BridgeAlbumPick) {
        run(.pickingAlbum, committingEdits: false) {
            try await $0.setAlbum(pick)
        }
    }

    /// Record the place the person picked for a CUE sheet.
    func pickSheetPlace(_ sheetFileId: String, place: BridgeSheetPlace) {
        run(.pickingSheetPlace, committingEdits: false) {
            try await $0.setSheetPlace(sheetFileId, place)
        }
    }

    /// Stop the editor's work and the reads of its parts: the editor no
    /// longer shows.
    public func cancelTasks() {
        operationSerial += 1
        operationRun.cancel()
        // The sheet's views can run once more as it closes, and an observed
        // value set again would run them though nothing changed.
        if operation != nil { operation = nil }
        following?.stop()
        following = nil
    }

    /// Make the change of the form the person just made, as `send` does.
    private func write(
        _ change:
            @escaping @MainActor (ReleaseEditFormCommands) async throws ->
            BridgeRawReleaseEdit
    ) async -> CommitAnswer {
        // A failure shown is that of an earlier edit.
        failure = nil
        return await send(change)
    }

    /// Make one change of the form, and hold the values it leaves. Answers
    /// whether the form took the change, and shows why core refused it.
    private func send(
        _ change:
            @escaping @MainActor (ReleaseEditFormCommands) async throws ->
            BridgeRawReleaseEdit
    ) async -> CommitAnswer {
        await UnansweredCommand.run(counting: unanswered) {
            do {
                try await serially(applying: { self.values = $0 }) { [form] in
                    try await change(form)
                }
                return .stored
            }
            catch is CancellationError {
                return .notStored
            }
            catch {
                failure = DisplayError(error)
                return .notStored
            }
        }
    }

    /// Run `step` once the change made before it has finished, so the form
    /// takes the editor's changes in the order they were made. A step that
    /// succeeds ends once the editor's parts show the form it left. Cancelling
    /// the caller cancels the step.
    @discardableResult
    private func serially<Value: Sendable>(
        applying: @escaping @MainActor (Value) -> Void,
        _ step: @escaping @MainActor () async throws -> Value
    ) async throws -> Value {
        let task = changes.enqueue(counting: unanswered) {
            [self, form] () async -> Result<Value, any Error> in
            guard !Task.isCancelled else {
                return .failure(CancellationError())
            }
            let outcome: Result<Value, any Error>
            do { outcome = .success(try await step()) }
            catch { outcome = .failure(error) }
            facts = await form.facts()
            // The value and the facts it changed reach the views in one
            // update.
            if case .success(let value) = outcome {
                applying(value)
                await awaitFormDelivered(form)
            }
            return outcome
        }
        let outcome = await task.valueCancellingWithCaller()
        return try outcome.get()
    }

    /// Wait until the editor's parts show the form that `form` holds. The
    /// form stands either way, so a wait that fails only shows its error.
    private func awaitFormDelivered(_ form: ReleaseEditFormCommands) async {
        do { try await form.formDelivered() }
        catch {
            // A cancelled call and a closing runtime end the wait, and have
            // no error to show.
            if let shown = DisplayError(error) {
                logger.error(
                    "Waiting for the editor's parts failed: \(String(reflecting: error))"
                )
                failure = shown
            }
        }
    }

    private func begin(_ next: Operation) -> Int {
        operationSerial += 1
        operation = next
        return operationSerial
    }

    private func finish(_ serial: Int) {
        guard serial == operationSerial else { return }
        operation = nil
    }
}

extension ReleaseMetadataEditSession {
    /// The save that runs waits on a busy MusicBrainz, which the row says,
    /// and which Cancel can end.
    var saveWaits: Bool {
        guard case .saving(let save) = operation else { return false }
        return save?.wait.waits == true
    }

    /// Stop the save that waits on a busy MusicBrainz: it writes nothing,
    /// and the editor keeps the changes.
    func stopSave() {
        guard case .saving(let save) = operation else { return }
        save?.stop()
    }
}

extension ReleaseMetadataEditSession {
    /// Where the fields of the release send what the person does to them.
    var fieldWriter: ReleaseFieldWriter {
        ReleaseFieldWriter(
            // The editor's Save waits for the session's own queues.
            changeTasks: .uncounted,
            setField: { [weak self] field, value in
                guard let self else { return .notStored }
                return await write { try await $0.setField(field, value) }
            },
            // A list change is sent at its turn, which can come after core
            // refused the one before it, so its failure clears as the person
            // makes the change (`listChanging`), not as it is sent.
            changeLabels: { [weak self] changes in
                guard let self else { return .notStored }
                return await send { try await $0.changeLabels(changes) }
            },
            changeBarcodes: { [weak self] changes in
                guard let self else { return .notStored }
                return await send { try await $0.changeBarcodes(changes) }
            },
            listWrites: listWrites,
            listChanging: { [weak self] in self?.failure = nil },
            setPressingFact: { [weak self] fact in
                _ = await self?.write { try await $0.setPressingFact(fact) }
            },
            editAlbumPeople: { [weak self] edit in
                _ = await self?.write { try await $0.editAlbumPeople(edit) }
            }
        )
    }

    /// Make `change` to `track`, a row's track as the person saw it.
    func updateTrack(
        _ track: BridgeRawTrackEdit,
        _ change: BridgeTrackChange
    ) async -> CommitAnswer {
        await write { try await $0.changeTrack(track.id, change) }
    }
}

extension ReleaseMetadataEditSession {
    /// Apply the catalog release `link` picks: every value the form, the
    /// tracks and the album show becomes what it gives, unsaved until Save.
    func apply(_ link: BridgePressingLink) {
        let apply = commands.catalogApply()
        replaceValues(.applying(apply)) {
            try await $0.apply(link, apply?.bridgeApply)
        }
    }

    /// Replace every value with what the release's own files say, unsaved
    /// until Save.
    func applyFileTags() {
        replaceValues(.readingFileTags) { try await $0.applyFileTags() }
    }

    /// Clear the metadata, keeping the tracks' places and the records,
    /// unsaved until Save.
    func clearMetadata() {
        replaceValues(.clearing) { try await $0.clear() }
    }

    /// Drop the release's catalog records; Save writes the release with
    /// none.
    func unlink() {
        run(.unlinking, committingEdits: false) { try await $0.unlink() }
    }

    /// Run `command`, which replaces the form's values, as `operation`, once
    /// the fields have committed what the person typed, and hold the values
    /// it returns.
    private func replaceValues(
        _ operation: Operation,
        _ command:
            @escaping @MainActor (ReleaseEditFormCommands) async throws ->
            BridgeRawReleaseEdit
    ) {
        run(
            operation,
            committingEdits: true,
            producing: command,
            applying: { self.values = $0 }
        )
    }

    /// Run `step` on the form as `operation`, after the change made before
    /// it, first committing what the person typed in the fields when
    /// `committingEdits`, and not at all when the form does not take that. A
    /// failure shows under the action row.
    private func run(
        _ operation: Operation,
        committingEdits: Bool,
        _ step:
            @escaping @MainActor (ReleaseEditFormCommands) async throws -> Void
    ) {
        run(
            operation,
            committingEdits: committingEdits,
            producing: step,
            applying: { _ in }
        )
    }

    /// As `run(_:committingEdits:_:)`, for a step that produces a value:
    /// `applying` takes the value in the same update as the form's facts.
    private func run<Value: Sendable>(
        _ operation: Operation,
        committingEdits: Bool,
        producing step:
            @escaping @MainActor (ReleaseEditFormCommands) async throws -> Value,
        applying: @escaping @MainActor (Value) -> Void
    ) {
        let serial = begin(operation)
        failure = nil
        operationRun.replace(counting: unanswered) { [self] in
            if committingEdits {
                let answer = await editingCommands.commitActiveEdits()
                guard !Task.isCancelled, answer == .stored else {
                    finish(serial)
                    return
                }
            }
            do {
                try await serially(applying: applying) { [form] in
                    try await step(form)
                }
            }
            catch is CancellationError {}
            catch {
                failure = DisplayError(error)
            }
            finish(serial)
        }
    }

    /// Record the audio file `audioFileId` the person picked for the FILE
    /// line `fileReference` of the CUE sheet `sheetFileId`, or, for `nil`,
    /// that the line plays no audio.
    func pickSheetFile(
        _ sheetFileId: String,
        fileReference: String,
        audioFileId: String?
    ) {
        run(.pickingSheetFile, committingEdits: false) {
            try await $0.setSheetFile(sheetFileId, fileReference, audioFileId)
        }
    }

    /// Why the form can't be saved, as core says; `nil` while it can.
    var validationMessage: String? {
        facts.invalid?.localizedMessage
    }

    var isBusy: Bool {
        operation != nil
    }

    /// The line a save shows while it reads the audio files the form binds
    /// CUE sheets' FILE lines to; `nil` while no such save runs, and once the
    /// save waits on MusicBrainz, which it does after the read.
    var readingLine: String? {
        guard case .saving = operation, !saveWaits,
            let names = filesToRead
        else { return nil }
        return localizedCoreString(
            "ui.release_edit.reading_files",
            names.formatted(.list(type: .and))
        )
    }

    /// The catalog apply that runs, for the line that names the network
    /// read it waits on; `nil` while none runs.
    var catalogApplying: CatalogApplying? {
        guard case .applying(let apply) = operation else { return nil }
        return CatalogApplying(apply: apply)
    }
}

/// A catalog apply the release editor runs: the bridge's apply, whose row
/// holds the network read it waits on, or `nil` where no bridge is behind
/// the editor.
struct CatalogApplying {
    let apply: (any CatalogApplySource)?
}
