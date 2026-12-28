import BaeKit
import BaeKitStore
import Combine
import Foundation
import os.log

private let logger = Logger.bae("Outputs")

/// Controls for the export queue: enqueue a release export
/// out to a folder, pause/resume the queue, and cancel a release's export.
/// Mirrors `Downloads`, wrapping the corresponding `handle.*` methods. The queue itself lives in the core; the Storage Manager's
/// inspector reads a release's entry in it.
public final class Outputs: Sendable, Observable {
    /// Enqueue a verbatim release export to `targetDir`. It joins the serial
    /// output queue; the worker drains it one release at a time. The queue
    /// arrives through its live read, and each export's percent through its
    /// transfers.
    public let enqueueExport:
        @Sendable (_ releaseId: String, _ targetDir: URL) async throws ->
            Void
    /// Enqueue a release-level save to `targetDir` under `presetId`. The preset
    /// is captured whole at enqueue, so a later config edit can't drift it.
    public let enqueueReleaseSave:
        @Sendable (
            _ releaseId: String, _ targetDir: URL, _ presetId: String
        ) async throws -> Void
    /// Pause or resume the output queue. In-flight work finishes; the queue
    /// stops starting new operations until resumed.
    public let setOutputsPaused: @Sendable (_ paused: Bool) async throws -> Void
    /// Cancel a release's export — drops a queued/failed entry or aborts the
    /// in-flight one (a partial copy never lands its destination file).
    public let cancelOutput:
        @Sendable (_ releaseId: String) async throws -> Void
    /// Subscribe to the live query of one save preset, by id, for the
    /// preset's edit sheet.
    public let subscribeSavePreset:
        @Sendable (_ id: String) throws -> PulledValues<BridgeSavePreset?>
    /// The save formats in the order a save panel's menu lists them, read
    /// live, with the one its pop-up shows chosen for the format the person
    /// selected: that format while a row holds it, else the last used one.
    public let subscribeSaveChoice:
        @Sendable (_ selected: String) throws -> SaveChoiceRead
    /// Add a new format after the others and answer its id. Core makes it
    /// and names it from the stored formats in the same write, the number in
    /// the digits of the app's language.
    private let writeAddNewSavePreset: @Sendable () async throws -> String
    /// Combine's subjects take sends from any thread.
    nonisolated(unsafe)
        private let addedSavePresetSubject = PassthroughSubject<String, Never>()
    /// The id of each format the person adds, sent once core has saved it.
    /// An event, not state: each open save panel chooses the format when it
    /// hears it.
    public var addedSavePresets: AnyPublisher<String, Never> {
        addedSavePresetSubject.eraseToAnyPublisher()
    }
    /// Rename the save preset with the id. When another preset already has
    /// the name, core returns taken and saves nothing.
    public let renameSavePreset:
        @Sendable (_ id: String, _ name: String) async throws ->
            BridgeSavePresetWrite
    /// Set the bit depth or the bitrate of the save preset with the id.
    public let changeSavePresetQuality:
        @Sendable (_ id: String, _ quality: BridgeSaveQuality) async throws ->
            Void
    /// Switch the save preset with the id to the format. Core keeps the
    /// codec's setting that still applies and renames a name still as it was
    /// made, from the stored presets, in the same write.
    public let changeSavePresetFormat:
        @Sendable (_ id: String, _ format: BridgeSaveFormat) async throws ->
            Void
    /// Delete the save preset with the id.
    public let deleteSavePreset: @Sendable (_ id: String) async throws -> Void
    /// Set the one file name pattern every save names its files by.
    public let setFilenamePieces:
        @Sendable (_ pieces: [BridgeSaveFilenamePiece]) async throws -> Void
    /// Set whether each saved file embeds the release's cover.
    public let setSaveEmbedCover: @Sendable (_ on: Bool) async throws -> Void
    /// Set whether a release save writes the cover as cover.jpg in its folder.
    public let setSaveCoverFile: @Sendable (_ on: Bool) async throws -> Void
    /// Set whether each saved file carries ReplayGain tags.
    public let setSaveLoudnessTags: @Sendable (_ on: Bool) async throws -> Void
    /// Set the folder name pattern a release save names its folder by.
    public let setFolderPieces:
        @Sendable (_ pieces: [BridgeSaveFolderPiece]) async throws -> Void

    public init(
        enqueueExport:
            @escaping @Sendable (String, URL)
            async throws -> Void =
            { _, _ in
            },
        enqueueReleaseSave:
            @escaping @Sendable (String, URL, String)
            async throws -> Void =
            { _, _, _ in
            },
        setOutputsPaused: @escaping @Sendable (Bool) async throws -> Void = {
            _ in
        },
        cancelOutput: @escaping @Sendable (String) async throws -> Void = {
            _ in
        },
        // A stub has no core, so subscribeSavePreset throws
        // CancellationError and the caller's read ends at once.
        subscribeSavePreset:
            @escaping @Sendable (String) throws -> PulledValues<
                BridgeSavePreset?
            > = {
                _ in throw CancellationError()
            },
        subscribeSaveChoice:
            @escaping @Sendable (String) throws -> SaveChoiceRead = { _ in
                throw CancellationError()
            },
        // A stub has no core to make a format, so the add throws
        // CancellationError.
        addNewSavePreset: @escaping @Sendable () async throws -> String = {
            throw CancellationError()
        },
        renameSavePreset:
            @escaping @Sendable (String, String) async throws ->
            BridgeSavePresetWrite = { _, _ in .saved },
        changeSavePresetQuality:
            @escaping @Sendable (String, BridgeSaveQuality) async throws
            -> Void = { _, _ in
            },
        changeSavePresetFormat:
            @escaping @Sendable (String, BridgeSaveFormat) async throws -> Void =
            { _, _ in
            },
        deleteSavePreset: @escaping @Sendable (String) async throws -> Void = {
            _ in
        },
        setFilenamePieces:
            @escaping @Sendable ([BridgeSaveFilenamePiece]) async throws
            -> Void = { _ in
            },
        setFolderPieces:
            @escaping @Sendable ([BridgeSaveFolderPiece]) async throws
            -> Void = { _ in
            },
        setSaveEmbedCover: @escaping @Sendable (Bool) async throws -> Void = {
            _ in
        },
        setSaveCoverFile: @escaping @Sendable (Bool) async throws -> Void = {
            _ in
        },
        setSaveLoudnessTags:
            @escaping @Sendable (Bool) async throws -> Void = { _ in
            }
    ) {
        self.enqueueExport = enqueueExport
        self.enqueueReleaseSave = enqueueReleaseSave
        self.setOutputsPaused = setOutputsPaused
        self.cancelOutput = cancelOutput
        self.subscribeSavePreset = subscribeSavePreset
        self.subscribeSaveChoice = subscribeSaveChoice
        self.writeAddNewSavePreset = addNewSavePreset
        self.renameSavePreset = renameSavePreset
        self.changeSavePresetQuality = changeSavePresetQuality
        self.changeSavePresetFormat = changeSavePresetFormat
        self.deleteSavePreset = deleteSavePreset
        self.setFilenamePieces = setFilenamePieces
        self.setFolderPieces = setFolderPieces
        self.setSaveEmbedCover = setSaveEmbedCover
        self.setSaveCoverFile = setSaveCoverFile
        self.setSaveLoudnessTags = setSaveLoudnessTags
    }

    /// Add a new format after the others and answer its id. When core saves
    /// it, every open save panel hears the add and chooses the format.
    public func addNewSavePreset() async throws -> String {
        let id = try await writeAddNewSavePreset()
        addedSavePresetSubject.send(id)
        return id
    }

    /// The text the app's language writes 0 as: core writes the number of a
    /// format's name ("FLAC (2)") in that language's digits.
    public static var zeroDigit: String {
        (0 as Int).formatted()
    }

    public convenience init(
        handle: any AppHandleProtocol,
        unanswered: UnansweredCount?,
        bugReporter: BugReports
    ) {
        let settings = { @Sendable in handle.settings() }
        let saveChoice = Outputs.saveChoice(handle, unanswered, bugReporter)
        self.init(
            enqueueExport: {
                try await handle.transfers()
                    .enqueueExport(
                        releaseId: $0,
                        targetDir: $1.pathBytes
                    )
            },
            enqueueReleaseSave: {
                try await handle.transfers()
                    .enqueueReleaseSave(
                        releaseId: $0,
                        targetDir: $1.pathBytes,
                        presetId: $2
                    )
            },
            setOutputsPaused: {
                try await handle.transfers().setOutputsPaused(paused: $0)
            },
            cancelOutput: {
                try await handle.transfers().cancelOutput(releaseId: $0)
            },
            subscribeSavePreset: {
                PulledValues(
                    settings().subscribeSavePreset(id: $0),
                    unanswered: unanswered
                )
            },
            subscribeSaveChoice: saveChoice,
            addNewSavePreset: {
                try await settings()
                    .addNewSavePreset(zeroDigit: Outputs.zeroDigit)
            },
            renameSavePreset: {
                try await settings().renameSavePreset(id: $0, name: $1)
            },
            changeSavePresetQuality: {
                try await settings()
                    .changeSavePresetQuality(id: $0, quality: $1)
            },
            changeSavePresetFormat: Outputs.formatChange(handle: handle),
            deleteSavePreset: { try await settings().deleteSavePreset(id: $0) },
            setFilenamePieces: {
                try await settings().setFilenamePieces(pieces: $0)
            },
            setFolderPieces: {
                try await settings().setFolderPieces(pieces: $0)
            },
            setSaveEmbedCover: {
                try await settings().setSaveEmbedCover(on: $0)
            },
            setSaveCoverFile: { try await settings().setSaveCoverFile(on: $0) },
            setSaveLoudnessTags: {
                try await settings().setSaveLoudnessTags(on: $0)
            }
        )
    }

    /// The call that switches a format to another codec, naming any number
    /// in its new name in the app's language's digits.
    private static func formatChange(handle: any AppHandleProtocol)
        -> @Sendable (_ id: String, _ format: BridgeSaveFormat) async throws ->
        Void
    {
        { id, format in
            try await handle.settings()
                .changeSavePresetFormat(
                    id: id,
                    format: format,
                    zeroDigit: Outputs.zeroDigit
                )
        }
    }

    /// The read of the format a save panel's pop-up shows, with the call
    /// that moves its selection.
    private static func saveChoice(
        _ handle: any AppHandleProtocol,
        _ unanswered: UnansweredCount?,
        _ bugReporter: BugReports
    ) -> @Sendable (_ selected: String) throws -> SaveChoiceRead {
        { selected in
            let read = handle.settings()
                .subscribeSaveChoice(selected: selected)
            return SaveChoiceRead(
                rows: PulledValues(read, unanswered: unanswered),
                reportingTo: bugReporter,
                select: { try read.select(presetId: $0) }
            )
        }
    }

    #if DEBUG
        // periphery:ignore
        static func stub() -> Outputs {
            Outputs()
        }
    #endif
}

/// The formats a save panel's pop-up lists, in menu order, and which of them
/// it shows chosen.
public struct SaveChoices: Sendable {
    public let presets: [BridgeSavePreset]
    /// The index in `presets` of the chosen format.
    public let chosen: Int
}

/// A save panel's read of the format its pop-up shows: the values core
/// answers, and the call that moves the selection the answer is for.
public struct SaveChoiceRead: Sendable {
    public let values: PulledValues<SaveChoices>
    public let select: @Sendable (_ presetId: String) throws -> Void

    /// The read of `rows`, core's answers. An answer that marks no format
    /// chosen is a bug, which goes to `bugReporter`, and the read fails with
    /// it.
    public init(
        rows: PulledValues<[BridgeSaveChoiceRow]>,
        reportingTo bugReporter: BugReports,
        select: @escaping @Sendable (_ presetId: String) throws -> Void
    ) {
        values = PulledValues(rows, unanswered: rows.unanswered) { rows in
            guard let chosen = rows.firstIndex(where: \.chosen) else {
                throw logger.reportBug(
                    operation: "Read the save formats",
                    detail: "the read marked no format chosen",
                    to: bugReporter
                )
            }
            return SaveChoices(presets: rows.map(\.preset), chosen: chosen)
        }
        self.select = select
    }
}
