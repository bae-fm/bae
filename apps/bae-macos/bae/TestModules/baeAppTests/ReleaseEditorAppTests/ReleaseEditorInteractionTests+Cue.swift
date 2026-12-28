import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorInteractionTests {
    @Test("Picking Disc 2 moves the CUE sheet's caption and tracks")
    func movesCueSheet() async throws {
        try await EditorFixture.open(handle: EditorCue.handle()) {
            run in
            try await EditorFixture.openEditor(in: run)
            let menu = try await run.layerElement("Side or disc")
            #expect(
                try run.field("Side or disc", shows: "Disc 1", in: menu.window)
            )
            try run.press(menu)
            let second = try await menuLine("Disc 2", in: run)
            let over = try await run.overBudget(
                .releaseEditor(.moveReleaseCueSheet)
            ) {
                #expect(second.accessibilityPerformPress())
            }
            #expect(
                try run.field("Side or disc", shows: "Disc 2", in: menu.window)
            )
            let place = BridgeSheetPlace.on(side: .firstOf(2))
            #expect(
                run.calls("releaseEdit.withSheetPlace") == [
                    "disc.cue, \(place)"
                ]
            )
            #expect(
                try run.layerWords(in: menu.window).contains("Disc audio.cue")
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Picking audio for the CUE FILE reference updates its caption")
    func changesCueAudioFile() async throws {
        try await EditorFixture.open(handle: EditorCue.handle()) {
            run in
            try await EditorFixture.openEditor(in: run)
            let audio = try await run.layerElement("Audio file")
            try run.press(audio)
            let alternative = try await menuLine(
                EditorCue.replacement.name,
                in: run
            )
            let over = try await run.overBudget(
                .releaseEditor(.rebindReleaseCueFile)
            ) {
                #expect(alternative.accessibilityPerformPress())
            }
            #expect(
                try run.field(
                    "Audio file",
                    shows: EditorCue.replacement.name,
                    in: audio.window
                )
            )
            let file = String(
                describing: Optional(EditorCue.replacement.fileId)
            )
            #expect(
                run.calls("releaseEdit.withSheetFile") == [
                    "disc.cue, Disc audio.wav, \(file)"
                ]
            )
            #expect(
                try run.layerWords(in: audio.window).contains("Disc audio.cue")
            )
            #expect(
                try run.layerWords(in: audio.window).contains("Disc audio.flac")
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Ignoring the CUE sheet leaves an unsaved track and moves the sheet to Files"
    )
    func ignoresCueSheet() async throws {
        try await EditorFixture.open(handle: EditorCue.handle()) {
            run in
            try await EditorFixture.openEditor(in: run)
            let ignored = localizedCoreString("ui.import.sheet.ignored")
            let (sheet, option) = try await cueIgnoreOption(in: run)
            let over = try await run.overBudget(
                .releaseEditor(.ignoreReleaseCueSheet)
            ) {
                #expect(option.accessibilityPerformPress())
            }
            #expect(
                run.calls("releaseEdit.withSheetPlace") == [
                    "disc.cue, \(BridgeSheetPlace.ignored)"
                ]
            )
            #expect(
                try run.field("Side or disc", shows: ignored, in: sheet)
            )
            #expect(
                try run.field("Title", shows: "Disc audio", in: sheet)
            )
            #expect(try !run.layerWords(in: sheet).contains("Play"))
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A press on an added track's artist field opens no picker")
    func refusesAddedTracksArtist() async throws {
        try await EditorFixture.open(handle: EditorCue.handle()) { run in
            let sheet = try await openWithIgnoredCue(in: run)
            let artist = try #require(
                AccessibilityTree.layerNodes(in: sheet)
                    .first {
                        $0.role == "AXButton"
                            && run.names($0).contains("Album artist")
                    },
                "the editor lists no artist field on the added track"
            )
            #expect(!artist.enabled)
            let over = try await run.overBudget(
                .releaseEditor(.pressAddedTrackArtist)
            ) {
                try run.press(LayerControl(window: sheet, node: artist))
            }
            #expect(
                sheet.childWindows?.contains { $0 is NSPanel && $0.isVisible }
                    != true
            )
            #expect(run.calls("releaseEdit.withTrackChange").isEmpty)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A file that is too short for the CUE sheet stays disabled")
    func refusesShortCueAudioFile() async throws {
        try await EditorFixture.open(
            handle: EditorCue.handle(refusingShortFile: true)
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let audio = try await run.layerElement("Audio file")
            try run.press(audio)
            let key = try #require(
                bridgeSheetBindingOfferKey(offer: .refusedTiming)
            )
            let option = try await menuLine(
                "Short clip.flac: \(localizedCoreString(key))",
                in: run
            )
            #expect(!option.isAccessibilityEnabled())
            let over = try await run.overBudget(
                .releaseEditor(.refuseCueAudioFile)
            ) {
                _ = option.accessibilityPerformPress()
            }
            #expect(run.calls("releaseEdit.withSheetFile").isEmpty)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(
                try run.field(
                    "Audio file",
                    shows: "Disc audio.flac",
                    in: audio.window
                )
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A sheet's menus describe what their values leave out")
    func aSheetsMenusDescribeWhatTheirValuesLeaveOut() async throws {
        try await EditorFixture.open(handle: EditorCue.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let side = try await run.layerElement("Side or disc")
            let window = side.window.sheetRoot
            #expect(
                try AccessibilityTree.help(
                    of: window,
                    roles: HostedMenus.roles,
                    named: "Side or disc"
                ) == [localizedCoreString("ui.import.sheet.place_help")]
            )
            // The file menu's value names the file, so it has no help to read
            // the name again.
            #expect(
                try AccessibilityTree.help(
                    of: window,
                    roles: HostedMenus.roles,
                    named: "Audio file"
                ) == [nil]
            )
        }
    }

    @Test("Saving an ignored CUE sheet shows its ring with no Reading line")
    func savingAnIgnoredSheetShowsItsRing() async throws {
        let handle = try EditorCue.handle(save: { _, snapshot, _ in
            (EditorFixture.album.album.id, snapshot)
        })
        try await EditorFixture.open(handle: handle) { run in
            let sheet = try await openWithIgnoredCue(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor to offer to save"
            )
            handle.line.hold(call: "saveReleaseEdit")
            try run.press(save)
            try await run.settled("Save to reach core") {
                !run.calls("saveReleaseEdit").isEmpty
            }
            #expect(
                sheet.contentView?
                    .firstDescendant(ofType: ProgressRingNSView.self) != nil
            )
            let words = try run.layerWords(in: sheet)
            #expect(!words.contains { $0.hasPrefix("Reading") }, "\(words)")
            handle.line.release(call: "saveReleaseEdit")
            try await run.settled("the editor to close") {
                run.window.attachedSheet == nil
            }
        }
    }

    func openWithIgnoredCue(in run: HarnessWindow) async throws -> NSWindow {
        try await EditorFixture.openEditor(in: run)
        let (sheet, option) = try await cueIgnoreOption(in: run)
        try #require(option.accessibilityPerformPress())
        try await run.settled("the CUE sheet to be ignored") {
            run.calls("releaseEdit.withSheetPlace") == [
                "disc.cue, \(BridgeSheetPlace.ignored)"
            ]
        }
        return sheet
    }

    private func cueIgnoreOption(in run: HarnessWindow) async throws
        -> (NSWindow, NSAccessibilityElement)
    {
        let menu = try await run.layerElement("Side or disc")
        try run.press(menu)
        let option = try await menuLine(
            localizedCoreString("ui.import.sheet.ignored"),
            in: run
        )
        return (menu.window, option)
    }
}

enum EditorCue {
    static let replacement = BridgeMappingContainer(
        fileId: "disc-rip.flac",
        name: "Disc audio (rip).flac"
    )

    @MainActor
    static func handle(
        refusingShortFile: Bool = false,
        save: EditorFixture.Save? = nil
    ) throws -> FakeAppHandle {
        var opening = EditorFixture.opening
        opening.tracks =
            ReleaseEditorTests.twoTrackRelease(shared: true).draft.sides
        opening.files = [
            .file(file: PreviewData.libraryReleaseFiles[2]),
            audioFile(replacement),
        ]
        if refusingShortFile {
            guard
                case .sheet(var caption, let rows) = opening.tracks?.first?.runs
                    .first,
                case .one(var reference) = caption.boundAudio,
                case .listed(var options) = reference.choices
            else {
                throw EditorFixture.ScriptError(
                    "The short-file case needs a CUE sheet with one FILE reference."
                )
            }
            options.append(
                BridgeSheetBindingOption(
                    fileId: "short.flac",
                    name: "Short clip.flac",
                    offer: .refusedTiming
                )
            )
            reference.choices = .listed(options: options)
            caption.boundAudio = .one(line: reference)
            opening.tracks = [
                BridgeTrackTableSide(
                    side: .flat,
                    runs: [.sheet(sheet: caption, rows: rows)]
                )
            ]
        }
        return EditorFixture.handle(
            opening: opening,
            change: change,
            save: save
        )
    }

    @MainActor
    static func handleForTrackDataWarning() throws -> FakeAppHandle {
        try handle(save: saveTrackLayout)
    }

    private nonisolated static func saveTrackLayout(
        _: FakeAlbums,
        _ snapshot: FakeReleaseEditSnapshot,
        _ consent: Bool
    ) throws -> (albumId: String, form: FakeReleaseEditSnapshot) {
        try #require(
            snapshot.files?
                .contains { row in
                    if case .sheet(let sheet) = row {
                        return sheet.assigned == nil
                    }
                    return false
                } == true,
            "Saving the layout must keep the CUE sheet ignored."
        )
        guard consent else {
            throw BridgeError.Diagnostic(
                category: .trackDataWouldBeLost,
                detail: "A track has a rating."
            )
        }
        var saved = snapshot
        saved.changed = false
        return (EditorFixture.album.album.id, saved)
    }

    private static func change(
        _ opening: FakeReleaseEditSnapshot,
        _ edit: FakeReleaseEditForm.Edit
    )
        throws -> FakeReleaseEditSnapshot
    {
        guard
            case .sheet(var caption, let rows) = opening.tracks?.first?.runs
                .first
        else {
            throw EditorFixture.ScriptError(
                "The CUE fixture needs a sheet for \(edit)."
            )
        }
        var answer = opening
        answer.changedParts = [.tracks]
        switch edit {
        case .sheetPlace(.ignored):
            caption.assigned = nil
            try useWholeAudioFile(in: &answer, withIgnoredSheet: caption)
            // The save measures the release's audio and reads no other file.
            answer.filesToRead = []
            answer.changedParts.insert(.filesToRead)
        case .sheetPlace:
            caption.assigned = .disc(2)
            answer.tracks = [
                BridgeTrackTableSide(side: .disc(disc: 1), runs: []),
                BridgeTrackTableSide(
                    side: .disc(disc: 2),
                    runs: [.sheet(sheet: caption, rows: rows)]
                ),
            ]
        case .sheetFile:
            guard case .one(var reference) = caption.boundAudio else {
                throw EditorFixture.ScriptError(
                    "The CUE fixture needs one FILE reference."
                )
            }
            reference.bound = replacement
            caption.bound = .describes(container: replacement)
            caption.boundAudio = .one(line: reference)
            answer.tracks = [
                BridgeTrackTableSide(
                    side: .flat,
                    runs: [.sheet(sheet: caption, rows: rows)]
                )
            ]
            answer.filesToRead = [replacement.name]
            let old = BridgeMappingContainer(
                fileId: "disc.flac",
                name: "Disc audio.flac"
            )
            answer.files = [
                .file(file: PreviewData.libraryReleaseFiles[2]), audioFile(old),
            ]
            answer.changedParts.formUnion([.files, .filesToRead])
        default:
            throw EditorFixture.ScriptError(
                "The CUE fixture has no answer for \(edit)."
            )
        }
        answer.changed = true
        return answer
    }

    private static func useWholeAudioFile(
        in answer: inout FakeReleaseEditSnapshot,
        withIgnoredSheet caption: BridgeSheetGroup
    ) throws {
        let files = try #require(
            answer.files,
            "The fixture must keep the document and alternate audio file."
        )
        guard case .one(let reference) = caption.boundAudio,
            let bound = reference.bound
        else {
            throw EditorFixture.ScriptError(
                "The ignored CUE sheet needs its bound audio file."
            )
        }
        let row = PreviewData.wholeFileRow(
            EditorFixture.tracks[0],
            fileId: bound.fileId,
            name: bound.name,
            lengthMs: UInt64(EditorFixture.tracks.count)
                * FakeAlbumPage.runTrackDurationMs
        )
        answer.tracks = [
            BridgeTrackTableSide(
                side: .disc(disc: 1),
                runs: [.track(row: row)]
            ),
            BridgeTrackTableSide(side: .disc(disc: 2), runs: []),
        ]
        answer.files = [.sheet(sheet: caption)] + files
        answer.changedParts.insert(.files)
    }

    private static func audioFile(_ file: BridgeMappingContainer)
        -> BridgeMappingFileRow
    {
        .file(
            file: BridgeMappingFile(
                fileId: file.fileId,
                name: file.name,
                size: 30_000,
                audition: nil,
                role: .audio
            )
        )
    }
}
