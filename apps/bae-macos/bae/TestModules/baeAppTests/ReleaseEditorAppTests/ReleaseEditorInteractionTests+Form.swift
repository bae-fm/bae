import AppKit
import BaeKit
import BaeKitStore
import FakeCore
import Testing

@testable import BaeKitServices
@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorInteractionTests {
    @Test("Adding a track artist makes the track's credit explicit")
    func creditsTrackArtist() async throws {
        let clock = ManualClock()
        try await EditorFixture.open(
            handle: EditorFixture.handle(people: EditorFixture.artistSearch()),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let field = try await run.layerControl(
                named: "Album artist",
                "the track's inherited artist field"
            )
            try run.press(field)
            let search = try await run.layerElement("Person")
            let add = try await EditorFixture.typeArtist(
                in: search.window,
                run: run,
                clock: clock
            )
            let over = try await run.overBudget(
                .releaseEditor(.addReleaseTrackArtist)
            ) {
                try run.press(add)
            }
            let change = BridgeTrackChange.artists(
                edit: .add(credit: EditorFixture.newArtist)
            )
            #expect(
                run.calls("releaseEdit.withTrackChange")
                    == ["\(EditorFixture.tracks[0].id), \(change)"]
            )
            #expect(
                try run.layerWords(in: field.window)
                    .contains { $0.contains(EditorFixture.addedArtist) }
            )
            #expect(run.calls("releaseEdit.withAlbumPeopleEdit").isEmpty)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A track's Play button starts playback from the release editor")
    func playsTrackInEditor() async throws {
        let page = EditorFixture.album
        let first = try #require(
            page.page.trackList.trackGroups.first?.tracks.first
        )
        let track = page.listedTrack(first)
        let editorTrackId = track.trackId
        let playing = BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: editorTrackId,
                durationMs: track.durationMs
            ),
            display: .library(track: track)
        )
        let handle = EditorFixture.handle(playAnswer: .fakePlaying(playing))
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let play = try await run.layerControl(
                named: "Play",
                "the editor track's Play button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.playTrackInReleaseEditor)
            ) {
                try run.press(play)
                try await Wait.until(
                    by: ContinuousClock.now.advanced(by: .seconds(5))
                ) {
                    !run.calls("playRelease").isEmpty
                }
            }
            #expect(
                run.calls("playRelease") == [
                    "\(page.release.id), \(String(describing: Optional(editorTrackId))), false"
                ]
            )
            #expect(run.target.playbackStore.nowPlaying.isPlaying)
            #expect(
                run.target.playbackStore.nowPlaying.trackId == editorTrackId
            )
            #expect(run.window.attachedSheet === play.window)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
    @Test("Return commits the album year")
    func commitsAlbumYear() async throws {
        try await commitsYear(
            .albumYear,
            from: "1983",
            as: .releaseEditor(.editReleaseAlbumYear)
        )
    }

    @Test("Return commits the pressing year")
    func commitsPressingYear() async throws {
        try await commitsYear(
            .pressingYear,
            from: "1997",
            as: .releaseEditor(.editReleasePressingYear)
        )
    }

    @Test("Picking a search result files the release under the library album")
    func picksExistingAlbum() async throws {
        let clock = ManualClock()
        let album = EditorFixture.existingAlbum
        let handle = EditorFixture.handle()
        handle.seedAlbumSearch([
            album.title: .success([EditorFixture.existingAlbumResult])
        ])
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let editor = try #require(run.window.attachedSheet)
            _ = try await EditorFixture.searchAlbums(
                for: album.title,
                in: editor,
                run: run,
                clock: clock
            )
            let found = try await run.layerControl(
                containing: album.title,
                "the matching library album"
            )
            let over = try await run.overBudget(
                .releaseEditor(.pickExistingAlbumForRelease)
            ) {
                try run.press(found)
            }
            let pick = BridgeAlbumPick.album(albumId: album.id)
            #expect(run.calls("releaseEdit.withAlbum") == ["\(pick)"])
            #expect(
                try run.field(
                    "Album",
                    shows: FactList.joined([album.title, album.artistLine.text]
                    ),
                    in: editor
                )
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Confirming the track-data warning retries Save with consent")
    func confirmsDroppingTrackData() async throws {
        let handle = try EditorCue.handleForTrackDataWarning()
        try await EditorFixture.open(handle: handle) { run in
            let alert = try await trackDataWarning(in: run)
            let save = try run.button("Save", of: alert)
            let over = try await run.overBudget(
                .releaseEditor(.acceptDropReleaseTrackData)
            ) {
                HostedInput.press(save)
                try await EditorFixture.waitForSaveRequest(2, in: run)
            }
            #expect(run.window.attachedSheet == nil)
            #expect(run.target.uiStore.sheets.isEmpty)
            let requests = run.calls("saveReleaseEdit")
            #expect(requests.count == 2)
            #expect(
                requests.first?
                    .hasPrefix("\(EditorFixture.album.release.id), false, ")
                    == true
            )
            #expect(
                requests.last?
                    .hasPrefix("\(EditorFixture.album.release.id), true, ")
                    == true
            )
            #expect(try run.enabledElement(named: "Album options").enabled)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Cancelling the track-data warning keeps the edited form")
    func cancelsDroppingTrackData() async throws {
        let handle = try EditorCue.handleForTrackDataWarning()
        try await EditorFixture.open(handle: handle) { run in
            let alert = try await trackDataWarning(in: run)
            let editor = try #require(alert.sheetParent)
            let cancel = try run.button("Cancel", of: alert)
            let over = try await run.overBudget(
                .releaseEditor(.cancelDropReleaseTrackData)
            ) {
                HostedInput.press(cancel)
            }
            #expect(run.window.attachedSheet === editor)
            #expect(editor.attachedSheet == nil)
            #expect(
                try run.field(
                    "Side or disc",
                    shows: localizedCoreString("ui.import.sheet.ignored"),
                    in: editor
                )
            )
            #expect(run.calls("saveReleaseEdit").count == 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Choosing New album changes where the release files")
    func picksNewAlbum() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let picker = try #require(
                try run.enabledControl(
                    of: .popUpButton,
                    among: AccessibilityTree.layerNodes(in: sheet),
                    named: { $0 == "Album" }
                )
            )
            try run.press(LayerControl(window: sheet, node: picker))
            let choose = try await menuLine("New album", in: run)
            let over = try await run.overBudget(
                .releaseEditor(.pickNewAlbumForRelease)
            ) {
                #expect(choose.accessibilityPerformPress())
            }
            let album = try #require(
                try run.enabledControl(
                    of: .popUpButton,
                    among: AccessibilityTree.layerNodes(in: sheet),
                    named: { $0 == "Album" }
                )
            )
            guard case .text(let value) = album.value else {
                Issue.record("The album picker exposes no selected album.")
                return
            }
            #expect(value == "New album")
            #expect(
                run.calls("releaseEdit.withAlbum") == ["\(BridgeAlbumPick.new)"]
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The album picker returns the release to its records' album")
    func picksTheReleasesAlbumAgain() async throws {
        var opening = EditorFixture.opening
        opening.filedAlbum = .pickedNew
        try await EditorFixture.open(
            handle: EditorFixture.handle(opening: opening)
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let picker = try #require(
                try run.enabledControl(
                    of: .popUpButton,
                    among: AccessibilityTree.layerNodes(in: sheet),
                    named: { $0 == "Album" }
                )
            )
            try run.press(LayerControl(window: sheet, node: picker))
            let choose = try await menuLine(
                "Use the release’s album",
                in: run
            )
            let over = try await run.overBudget(
                .releaseEditor(.pickReleasesAlbumAgain)
            ) {
                #expect(choose.accessibilityPerformPress())
            }
            #expect(
                try run.field(
                    "Album",
                    shows: FactList.joined([
                        EditorFixture.album.album.title,
                        EditorFixture.kept.joined(separator: ", "),
                    ]),
                    in: sheet
                )
            )
            #expect(
                run.calls("releaseEdit.withAlbum")
                    == ["\(BridgeAlbumPick.records)"]
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Unlink drops the records and keeps the title and the Discogs notice")
    func unlinksRecords() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(opening: discogsForm())
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let unlink = try await run.layerControl(
                named: "Unlink",
                "the editor's Unlink button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.unlinkReleaseRecords)
            ) {
                try run.press(unlink)
            }
            #expect(try !run.layerWords(in: unlink.window).contains("Unlink"))
            #expect(
                try run.layerWords(in: unlink.window)
                    .contains(bridgeDiscogsDataNotice())
            )
            try EditorFixture.expectTitle(
                EditorFixture.album.album.title,
                in: unlink.window,
                run: run
            )
            #expect(
                run.calls("releaseEdit.unlinked") == [
                    EditorFixture.album.release.id
                ]
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Confirming Reset to file metadata replaces the form")
    func resetsToFileMetadata() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(opening: discogsForm())
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let confirm = try await metadataConfirmation(
                "Reset to file metadata",
                in: run
            )
            #expect(run.calls("applyReleaseEditFileTags").isEmpty)
            let over = try await run.overBudget(
                .releaseEditor(.resetReleaseToFileMetadata)
            ) {
                try await confirmMetadata(
                    confirm,
                    call: "applyReleaseEditFileTags",
                    in: run
                )
            }
            let sheet = try #require(run.window.attachedSheet)
            try EditorFixture.expectTitle(
                EditorFixture.fileTitle,
                in: sheet,
                run: run
            )
            #expect(try run.layerWords(in: sheet).contains("Unlink"))
            #expect(
                try !run.layerWords(in: sheet)
                    .contains(bridgeDiscogsDataNotice())
            )
            expectMetadataRequest("applyReleaseEditFileTags", in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Confirming Clear metadata empties the title and keeps the records")
    func clearsMetadata() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(opening: linkedForm())
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let confirm = try await metadataConfirmation(
                "Clear metadata",
                in: run
            )
            #expect(run.calls("clearReleaseEdit").isEmpty)
            let over = try await run.overBudget(
                .releaseEditor(.clearReleaseMetadata)
            ) {
                try await confirmMetadata(
                    confirm,
                    call: "clearReleaseEdit",
                    in: run
                )
            }
            let sheet = try #require(run.window.attachedSheet)
            let words = try run.layerWords(in: sheet)
            #expect(words.contains("Unlink"))
            #expect(!words.contains { $0.contains(EditorFixture.kept[0]) })
            #expect(
                words.contains(
                    BridgeValidationReason.emptyAlbumTitle.localizedMessage
                )
            )
            #expect(
                words.contains("Track 1.flac") && words.contains("Track 2.flac")
            )
            #expect(words.contains("Add medium"))
            #expect(!words.contains("Remove CD"))
            #expect(words.contains("Album artist"))
            let nodes = try AccessibilityTree.layerNodes(in: sheet)
            #expect(
                !nodes.contains { node in
                    guard case .text(let value) = node.value else {
                        return false
                    }
                    return run.names(node).contains("Album title")
                        && value == EditorFixture.album.album.title
                }
            )
            expectMetadataRequest("clearReleaseEdit", in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Save refuses the cleared form and leaves it open")
    func refusesToSaveClearedMetadata() async throws {
        let reason = BridgeValidationReason.emptyAlbumTitle
        let refuse: EditorFixture.Save = { _, _, _ in
            throw BridgeError.Diagnostic(
                category: .invalidEdit(reason: reason),
                detail: "The album has no title."
            )
        }
        let handle = EditorFixture.handle(opening: linkedForm(), save: refuse)
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let clear = try await metadataConfirmation(
                "Clear metadata",
                in: run
            )
            try await confirmMetadata(clear, call: "clearReleaseEdit", in: run)
            try await run.settled()
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.refuseToSaveClearedRelease)
            ) {
                try run.press(save)
            }
            let calls = run.calls("saveReleaseEdit")
            #expect(calls.count == 1)
            #expect(
                calls.first?
                    .hasPrefix("\(EditorFixture.album.release.id), false, ")
                    == true
            )
            #expect(run.window.attachedSheet === save.window)
            #expect(
                try run.layerWords(in: save.window)
                    .contains(reason.localizedMessage)
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A save that the library's close ends logs no error")
    func aSaveThatTheCloseEndsLogsNoError() async throws {
        let ended: EditorFixture.Save = { _, _, _ in
            throw BridgeError.ShuttingDown
        }
        let handle = EditorFixture.handle(save: ended)
        try await EditorFixture.open(
            handle: handle,
            debounceClock: ManualClock()
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let logged = LogCapture()
            let over = try await LogCapture.$current.withValue(logged) {
                try await run.overBudget(
                    .releaseEditor(.endReleaseSaveByClose)
                ) {
                    try run.press(save)
                }
            }
            #expect(
                !logged.lines.contains { $0.contains("ShuttingDown") },
                "\(logged.lines)"
            )
            #expect(run.calls("saveReleaseEdit").count == 1)
            #expect(run.window.attachedSheet === sheet)
            #expect(sheet.attachedSheet == nil)
            #expect(
                try !run.layerWords(in: sheet)
                    .contains { $0.contains("Save failed") }
            )
            try EditorFixture.expectTitle(
                EditorFixture.editedTitle,
                in: sheet,
                run: run
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A Clear metadata that the library's close ends logs no error")
    func aReplaceThatTheCloseEndsLogsNoError() async throws {
        let handle = EditorFixture.handle(
            opening: linkedForm(),
            change: { snapshot, edit in
                if case .clear = edit { throw BridgeError.ShuttingDown }
                return try EditorFixture.change(snapshot, edit)
            }
        )
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let confirm = try await metadataConfirmation(
                "Clear metadata",
                in: run
            )
            let logged = LogCapture()
            let over = try await LogCapture.$current.withValue(logged) {
                try await run.overBudget(
                    .releaseEditor(.endReleaseClearByClose)
                ) {
                    try await confirmMetadata(
                        confirm,
                        call: "clearReleaseEdit",
                        in: run
                    )
                }
            }
            #expect(
                !logged.lines.contains { $0.contains("ShuttingDown") },
                "\(logged.lines)"
            )
            let sheet = try #require(run.window.attachedSheet)
            #expect(sheet.attachedSheet == nil)
            try EditorFixture.expectTitle(
                EditorFixture.album.album.title,
                in: sheet,
                run: run
            )
            expectMetadataRequest("clearReleaseEdit", in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Reset to file metadata keeps the form when the audio is unavailable")
    func refusesToResetMissingFileMetadata() async throws {
        let failure = BridgeError.Diagnostic(
            category: .import,
            detail:
                "Track 1.flac is not on this device, so bae can't read its tags"
        )
        let handle = EditorFixture.handle(
            opening: linkedForm(),
            fileTagsFailure: failure
        )
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let confirm = try await metadataConfirmation(
                "Reset to file metadata",
                in: run
            )
            let over = try await run.overBudget(
                .releaseEditor(.refuseToResetReleaseFileTags)
            ) {
                try await confirmMetadata(
                    confirm,
                    call: "applyReleaseEditFileTags",
                    in: run
                )
            }
            let sheet = try #require(run.window.attachedSheet)
            let line = try #require(DisplayError(failure)?.line)
            #expect(try run.layerWords(in: sheet).contains(line))
            try EditorFixture.expectTitle(
                EditorFixture.album.album.title,
                in: sheet,
                run: run
            )
            expectMetadataRequest("applyReleaseEditFileTags", in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A stale Save leaves the edited form open and shows the error")
    func refusesToSaveChangedRelease() async throws {
        let failure = BridgeError.Diagnostic(
            category: .releaseChangedSinceOpened,
            detail: "The release changed after the editor opened."
        )
        let refuse: EditorFixture.Save = { _, _, _ in throw failure }
        try await EditorFixture.open(
            handle: EditorFixture.handle(save: refuse),
            debounceClock: ManualClock()
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.refuseStaleReleaseSave)
            ) {
                try run.press(save)
            }
            let line = try #require(DisplayError(failure)?.line)
            #expect(
                try run.layerWords(in: sheet).contains { $0.contains(line) }
            )
            try EditorFixture.expectTitle(
                EditorFixture.editedTitle,
                in: sheet,
                run: run
            )
            #expect(run.calls("saveReleaseEdit").count == 1)
            #expect(run.window.attachedSheet === sheet)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Committing a track title keeps its audio assignment")
    func commitsTrackTitle() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(),
            debounceClock: ManualClock()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            var track = EditorFixture.tracks[0]
            let field = try run.textField(showing: track.title, in: sheet)
            try EditorFixture.type(
                EditorFixture.editedTrack,
                into: field,
                in: run
            )
            let over = try await run.overBudget(
                .releaseEditor(.editReleaseTrackTitle)
            ) {
                try HostedInput.keyDown(.return, in: sheet)
            }
            track.title = EditorFixture.editedTrack
            let change = BridgeTrackChange.title(
                title: EditorFixture.editedTrack
            )
            #expect(
                run.calls("releaseEdit.withTrackChange")
                    == ["\(track.id), \(change)"]
            )
            _ = try run.textField(showing: track.title, in: sheet)
            #expect(try run.layerWords(in: sheet).contains("Track 1.flac"))
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Types a new title into `first`'s field and takes the focus to
    /// `second`'s, which sends the title. Returns the editor's Save button
    /// once `sent` is true.
    @MainActor
    private static func sendTrackTitle(
        over first: BridgeRawTrackEdit,
        leavingFor second: BridgeRawTrackEdit,
        in run: HarnessWindow,
        until what: String,
        _ sent: @MainActor () -> Bool
    ) async throws -> LayerControl {
        let sheet = try #require(run.window.attachedSheet)
        try EditorFixture.type(
            EditorFixture.editedTrack,
            into: try run.textField(showing: first.title, in: sheet),
            in: run
        )
        // A field's focus follows the responder a turn later, and one that
        // has not taken it sends nothing as it loses it.
        try await run.settled()
        try run.press(try run.textField(showing: second.title, in: sheet))
        try await run.settled(what, sent)
        return try await run.layerControl(
            named: "Save",
            "the editor's Save button"
        )
    }

    @Test("Save waits until a changed track title's row shows it")
    func savesTrackTitleOnceItsRowShowsIt() async throws {
        let (first, second) = (
            EditorFixture.tracks[0], EditorFixture.tracks[1]
        )
        let handle = EditorFixture.handle(save: EditorFixture.savedCredits)
        try await EditorFixture.open(
            handle: handle,
            debounceClock: ManualClock()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            handle.line.hold(read: "releaseEdit.tracks")
            let save = try await Self.sendTrackTitle(
                over: first,
                leavingFor: second,
                in: run,
                until: "core to take the title"
            ) {
                run.calls("releaseEdit.withTrackChange").count == 1
            }
            let over = try await run.overBudget(
                .releaseEditor(.saveBeforeTrackTitleRow)
            ) {
                try run.press(save)
                try await run.settled()
                _ = try run.textField(
                    showing: EditorFixture.editedTrack,
                    in: sheet
                )
                #expect(run.calls("saveReleaseEdit").isEmpty)

                // The held save keeps the editor open over the delivered row.
                handle.line.hold(call: "saveReleaseEdit")
                #expect(handle.line.handOn(read: "releaseEdit.tracks"))
                try await run.settled("Save to reach core") {
                    !run.calls("saveReleaseEdit").isEmpty
                }
                _ = try run.textField(
                    showing: EditorFixture.editedTrack,
                    in: sheet
                )
                #expect(run.calls("saveReleaseEdit").count == 1)

                handle.line.release(call: "releaseEdit.tracks")
                handle.line.release(call: "saveReleaseEdit")
                try await run.settled("the editor to close") {
                    run.window.attachedSheet == nil
                }
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// The fixture's changes, where the wait for the track rows to show a
    /// changed track fails with `failure`.
    private static func failingTracksWait(
        _ failure: BridgeError
    ) -> FakeReleaseEditForm.Change {
        { before, edit in
            var after = try EditorFixture.change(before, edit)
            if case .track = edit { after.deliveryFailures[.tracks] = failure }
            return after
        }
    }

    @Test("Save goes on after the wait for a changed track title fails")
    func savesAfterTheWaitForATrackTitleFails() async throws {
        let failure = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "The wait for the tracks failed."
        )
        let (first, second) = (
            EditorFixture.tracks[0], EditorFixture.tracks[1]
        )
        let handle = EditorFixture.handle(
            change: Self.failingTracksWait(failure),
            save: EditorFixture.savedCredits
        )
        try await EditorFixture.open(
            handle: handle,
            debounceClock: ManualClock()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let wait = "releaseEdit.tracks.formDelivered"
            handle.line.hold(call: wait)
            let save = try await Self.sendTrackTitle(
                over: first,
                leavingFor: second,
                in: run,
                until: "the editor to wait for the track rows"
            ) {
                run.calls(wait).count == 1
            }
            let line = try #require(DisplayError(failure)).line
            let over = try await run.overBudget(
                .releaseEditor(.saveAfterFailedTrackTitleWait)
            ) {
                try run.press(save)
                try await run.settled()
                _ = try run.textField(
                    showing: EditorFixture.editedTrack,
                    in: sheet
                )
                #expect(run.calls("saveReleaseEdit").isEmpty)

                // The held save keeps the editor open over the failure.
                handle.line.hold(call: "saveReleaseEdit")
                #expect(handle.line.handOnHeld(call: wait))
                try await run.settled("Save to reach core") {
                    !run.calls("saveReleaseEdit").isEmpty
                }
                #expect(
                    try run.layerWords(in: sheet)
                        .contains {
                            $0.contains(line)
                        }
                )

            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            handle.line.release(call: wait)
            handle.line.release(call: "saveReleaseEdit")
            try await run.settled("the editor to close") {
                run.window.attachedSheet == nil
            }
        }
    }

    @Test("Save keeps the form and says why a track title was refused")
    func refusesToSaveOverRefusedTrackTitle() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "The second title cannot be stored."
        )
        let (first, second) = (
            EditorFixture.tracks[0], EditorFixture.tracks[1]
        )
        // Core refuses the first track's title once, and the second's each
        // time, so Save sends both and only the first is stored.
        let firstRefused = Recorded(false)
        let handle = EditorFixture.handle(change: { before, edit in
            if case .track(let id, _) = edit {
                if id == second.id { throw refusal }
                if !firstRefused.value {
                    firstRefused.change { $0 = true }
                    throw refusal
                }
            }
            return try EditorFixture.change(before, edit)
        })
        try await EditorFixture.open(
            handle: handle,
            debounceClock: ManualClock()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            try EditorFixture.type(
                EditorFixture.editedTrack,
                into: try run.textField(showing: first.title, in: sheet),
                in: run
            )
            // A field's focus follows the responder a turn later, and one
            // that has not taken it sends nothing as it loses it.
            try await run.settled()
            // The second title takes the focus, which sends the first.
            let typed = "Second Edited Title"
            try EditorFixture.type(
                typed,
                into: try run.textField(showing: second.title, in: sheet),
                in: run
            )
            try await run.settled("core to refuse the first title") {
                run.calls("releaseEdit.withTrackChange").count == 1
            }
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.refuseSaveOverRefusedTrackTitle)
            ) {
                try run.press(save)
            }
            #expect(run.calls("releaseEdit.withTrackChange").count == 3)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(run.window.attachedSheet === sheet)
            let line = try #require(DisplayError(refusal)).line
            #expect(
                try run.layerWords(in: sheet).contains { $0.contains(line) }
            )
            _ = try run.textField(showing: EditorFixture.editedTrack, in: sheet)
            _ = try run.textField(showing: typed, in: sheet)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func commitsYear(
        _ field: BridgeCandidateEditField,
        from old: String,
        as interaction: Interaction
    ) async throws {
        let year = "2004"
        try await EditorFixture.open(
            handle: EditorFixture.handle(),
            debounceClock: ManualClock()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            try EditorFixture.type(
                year,
                into: try run.textField(showing: old, in: sheet),
                in: run
            )
            let over = try await run.overBudget(interaction) {
                try HostedInput.keyDown(.return, in: sheet)
            }
            #expect(run.calls("releaseEdit.withField") == ["\(field), \(year)"])
            #expect(
                try run.field(
                    field == .albumYear ? "Album year" : "Year",
                    shows: year,
                    in: sheet
                )
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private func metadataConfirmation(_ name: String, in run: HarnessWindow)
        async throws -> NSButton
    {
        try run.press(try await run.layerElement("Metadata"))
        try await run.chooseInMenu(name)
        _ = try await run.layerElement("\(name)?")
        let editor = try #require(run.window.attachedSheet)
        let alert = try #require(editor.attachedSheet)
        return try run.button(name, of: alert)
    }

    private func confirmMetadata(
        _ button: NSButton,
        call: String,
        in run: HarnessWindow
    ) async throws {
        HostedInput.press(button)
        try await Wait.until(by: ContinuousClock.now.advanced(by: .seconds(5)))
        {
            !run.calls(call).isEmpty
        }
    }

    private func expectMetadataRequest(_ name: String, in run: HarnessWindow) {
        let calls = run.calls(name)
        #expect(calls.count == 1)
        #expect(
            calls.first?.hasPrefix("\(EditorFixture.album.release.id), ")
                == true
        )
        #expect(calls.first?.contains(EditorFixture.album.album.title) == true)
        #expect(run.calls("saveReleaseEdit").isEmpty)
    }

    private func linkedForm() -> FakeReleaseEditSnapshot {
        var opening = EditorFixture.opening
        opening.head?.records = PreviewData.boardRecords("fixture-release")
        return opening
    }

    /// A linked form whose values came from Discogs.
    private func discogsForm() -> FakeReleaseEditSnapshot {
        var opening = linkedForm()
        opening.head?.discogsPage = PreviewData.web(
            "https://www.discogs.com/release/fixture-release"
        )
        return opening
    }

    private func trackDataWarning(in run: HarnessWindow) async throws
        -> NSWindow
    {
        let editor = try await openWithIgnoredCue(in: run)
        try await run.focus(editor)
        let save = try await run.layerControl(
            named: "Save",
            "the editor's Save button"
        )
        run.window.layoutIfNeeded()
        try await run.settled()
        try run.press(save)
        try await EditorFixture.waitForSaveRequest(1, in: run)
        return try await run.openSheet(over: editor)
    }

}
