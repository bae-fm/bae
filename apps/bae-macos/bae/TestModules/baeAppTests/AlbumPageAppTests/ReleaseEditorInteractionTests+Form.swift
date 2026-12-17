import AppKit
import BaeKit
import FakeCore
import Testing

@testable import BaeKitServices
@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorInteractionTests {
    @Test("Adding a track artist makes the track's credit explicit")
    func creditsTrackArtist() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle(people: EditorFixture.artistSearch())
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
                run: run
            )
            let over = try await run.overBudget(
                .releaseEditor(.addReleaseTrackArtist)
            ) {
                try run.press(add)
            }
            var track = PreviewData.releaseEdit(trackCount: 2).tracks[0]
            track.personAssignments = .explicit(assignments: [
                EditorFixture.newArtist
            ])
            #expect(run.calls("releaseEdit.withTrack") == ["\(track)"])
            #expect(
                try run.layerWords(in: field.window)
                    .contains { $0.contains(EditorFixture.addedArtist) }
            )
            #expect(run.calls("releaseEdit.withAlbumPeople").isEmpty)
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
        let editorTrackId = PreviewData.releaseEdit(trackCount: 2).tracks[0].id
        let playing = BridgeNowPlayingTrack(
            track: BridgePlayingTrack(
                trackId: editorTrackId,
                durationMs: track.durationMs
            ),
            display: .library(track: track)
        )
        let handle = EditorFixture.handle(playAnswer: .fakePlaying(playing))
        try await GridWindow.openFake(.landscape, handle: handle) { run in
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
                run.buttonNames()
                    .contains {
                        $0.hasPrefix("Now playing, \(track.display.title)")
                    }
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

    @Test("Choosing Official shows the pressing's new status")
    func choosesReleaseStatus() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let status = try await run.layerElement("Status")
            let nodes = try AccessibilityTree.layerNodes(in: status.window)
            let control = try #require(
                nodes.first {
                    $0.role != "AXStaticText"
                        && run.names($0).contains("Status")
                }
            )
            try run.press(LayerControl(window: status.window, node: control))
            let label = localizedCoreString(
                bridgeReleaseStatusKey(status: .official)
            )
            let choice = try await menuLine(label, in: run)
            let over = try await run.overBudget(
                .releaseEditor(.setReleaseStatus)
            ) {
                #expect(choice.accessibilityPerformPress())
            }
            let fact = BridgePressingFactEdit.status(status: .official)
            #expect(run.calls("releaseEdit.withPressingFact") == ["\(fact)"])
            #expect(
                try hasField(
                    named: "Status",
                    value: label,
                    in: status.window,
                    run: run
                )
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Picking a search result files the release under the library album")
    func picksExistingAlbum() async throws {
        let album = EditorFixture.existingAlbum
        let result = BridgeAlbumSearchResult(
            id: album.id,
            title: album.title,
            year: album.year,
            artistLine: album.artistLine,
            cover: album.cover
        )
        let handle = EditorFixture.handle()
        handle.seedAlbumSearch([album.title: [result]])
        try await GridWindow.openFake(.landscape, handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let editor = try #require(run.window.attachedSheet)
            let found = try await searchForAlbum(
                album.title,
                in: editor,
                run: run
            )
            let over = try await run.overBudget(
                .releaseEditor(.pickExistingAlbumForRelease)
            ) {
                try run.press(found)
            }
            let pick = BridgeAlbumPick.album(albumId: album.id)
            #expect(run.calls("releaseEdit.withAlbum") == ["\(pick)"])
            #expect(
                try hasField(
                    named: "Album",
                    value: album.title,
                    in: editor,
                    run: run
                )
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Confirming the track-data warning retries Save with consent")
    func confirmsDroppingTrackData() async throws {
        let handle = EditorCue.handleForTrackDataWarning()
        try await GridWindow.openFake(.landscape, handle: handle) { run in
            let alert = try await trackDataWarning(in: run)
            let save = try run.button("Save", of: alert)
            let over = try await run.overBudget(
                .releaseEditor(.acceptDropReleaseTrackData)
            ) {
                HostedInput.press(save)
                try await Wait.until(
                    by: ContinuousClock.now.advanced(by: .seconds(5))
                ) {
                    run.calls("saveReleaseEdit").count == 2
                }
                try await run.settled()
                try await EditorFixture.waitForEditorToClose(in: run)
            }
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
            #expect(try run.pageControl("Album options").enabled)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Cancelling the track-data warning keeps the edited form")
    func cancelsDroppingTrackData() async throws {
        let handle = EditorCue.handleForTrackDataWarning()
        try await GridWindow.openFake(.landscape, handle: handle) { run in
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
                try hasField(
                    named: "Side or disc",
                    value: localizedCoreString("ui.import.sheet.ignored"),
                    in: editor,
                    run: run
                )
            )
            #expect(run.calls("saveReleaseEdit").count == 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Choosing New album changes where the release files")
    func picksNewAlbum() async throws {
        try await GridWindow.openFake(
            .landscape,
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

    @Test("Add medium adds the chosen carrier with a count of one")
    func addsMedium() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            try run.press(try await run.layerElement("Add medium"))
            let name = bridgeMediumLabel(medium: .cassette).text
            let choice = try await menuLine(name, in: run)
            let over = try await run.overBudget(
                .releaseEditor(.addReleaseMedium)
            ) {
                #expect(choice.accessibilityPerformPress())
            }
            let sheet = try #require(run.window.attachedSheet)
            #expect(try run.layerWords(in: sheet).contains("Remove \(name)"))
            let fact = BridgePressingFactEdit.mediumCount(
                mediaCount: EditorFixture.addedMedium
            )
            #expect(run.calls("releaseEdit.withPressingFact") == ["\(fact)"])
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Unlink drops the records and keeps the title")
    func unlinksRecords() async throws {
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle(opening: linkedForm())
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
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle(opening: linkedForm())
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
            expectMetadataRequest("applyReleaseEditFileTags", in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Confirming Clear metadata empties the title and keeps the records")
    func clearsMetadata() async throws {
        try await GridWindow.openFake(
            .landscape,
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
            #expect(words.contains("Remove CD"))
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
        try await GridWindow.openFake(.landscape, handle: handle) { run in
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
                try await EditorFixture.pressSave(save, in: run)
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
        try await GridWindow.openFake(.landscape, handle: handle) { run in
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
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle(save: refuse)
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.refuseStaleReleaseSave)
            ) {
                try await EditorFixture.pressSave(save, in: run)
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
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            var track = PreviewData.releaseEdit(trackCount: 2).tracks[0]
            let field = try #require(
                try AccessibilityTree.layerNodes(in: sheet)
                    .first { node in
                        guard case .text(let value) = node.value else {
                            return false
                        }
                        return node.role == "AXTextField"
                            && value == track.title
                    }
            )
            try EditorFixture.type(
                EditorFixture.editedTrack,
                into: LayerControl(window: sheet, node: field),
                in: run
            )
            let over = try await run.overBudget(
                .releaseEditor(.editReleaseTrackTitle)
            ) {
                try HostedInput.keyDown(.return, in: sheet)
            }
            track.title = EditorFixture.editedTrack
            #expect(run.calls("releaseEdit.withTrack") == ["\(track)"])
            #expect(
                try AccessibilityTree.layerNodes(in: sheet)
                    .contains { node in
                        guard case .text(let value) = node.value else {
                            return false
                        }
                        return node.role == "AXTextField"
                            && value == track.title
                    }
            )
            #expect(try run.layerWords(in: sheet).contains("Track 1.flac"))
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    func menuLine(_ name: String, in run: GridWindow) async throws
        -> NSAccessibilityElement
    {
        try await run.settled("the menu to list \(name)") {
            OpenMenu.line(name) != nil
        }
        return try #require(OpenMenu.line(name))
    }

    private func searchForAlbum(
        _ title: String,
        in editor: NSWindow,
        run: GridWindow
    ) async throws -> LayerControl {
        let nodes = try AccessibilityTree.layerNodes(in: editor)
        let picker = try #require(
            run.enabledControl(
                of: .popUpButton,
                among: nodes,
                named: { $0 == "Album" }
            )
        )
        try run.press(LayerControl(window: editor, node: picker))
        try await run.chooseInMenu("Choose another album…")
        try await run.settled()
        let panel = try #require(
            editor.childWindows?.first { $0 is NSPanel && $0.isVisible }
        )
        let field = try #require(
            try AccessibilityTree.layerNodes(in: panel)
                .first { $0.role == "AXTextField" }
        )
        try run.press(LayerControl(window: panel, node: field))
        let text = try #require(panel.firstResponder as? NSTextView)
        text.insertText(title, replacementRange: text.selectedRange())
        let page = BridgePagedList.searchAlbums(query: title)
        try await Wait.until(by: ContinuousClock.now.advanced(by: .seconds(5)))
        {
            run.calls("subscribeListPage") == ["\(page), 0, \(UInt64.max)"]
        }
        return try await run.layerControl(
            containing: title,
            "the matching library album"
        )
    }

    private func commitsYear(
        _ field: BridgeCandidateEditField,
        from old: String,
        as interaction: Interaction
    ) async throws {
        let year = "2004"
        try await GridWindow.openFake(
            .landscape,
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let nodes = try AccessibilityTree.layerNodes(in: sheet)
            let entry = try #require(
                nodes.first { node in
                    guard case .text(let text) = node.value else {
                        return false
                    }
                    return node.role == "AXTextField" && text == old
                }
            )
            try EditorFixture.type(
                year,
                into: LayerControl(window: sheet, node: entry),
                in: run
            )
            let over = try await run.overBudget(interaction) {
                try HostedInput.keyDown(.return, in: sheet)
            }
            #expect(run.calls("releaseEdit.withField") == ["\(field), \(year)"])
            #expect(
                try hasField(
                    named: field == .albumYear ? "Album year" : "Year",
                    value: year,
                    in: sheet,
                    run: run
                )
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    func hasField(
        named name: String,
        value: String,
        in window: NSWindow,
        run: GridWindow
    ) throws -> Bool {
        try AccessibilityTree.layerNodes(in: window)
            .contains { node in
                guard case .text(let text) = node.value else { return false }
                return run.names(node).contains(name) && text == value
            }
    }

    private func metadataConfirmation(_ name: String, in run: GridWindow)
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
        in run: GridWindow
    ) async throws {
        HostedInput.press(button)
        try await Wait.until(by: ContinuousClock.now.advanced(by: .seconds(5)))
        {
            !run.calls(call).isEmpty
        }
    }

    private func expectMetadataRequest(_ name: String, in run: GridWindow) {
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
        var opening = EditorFixture.opening()
        opening.head?.records = PreviewData.boardRecords("fixture-release")
        return opening
    }

    private func trackDataWarning(in run: GridWindow) async throws -> NSWindow {
        let editor = try await openWithIgnoredCue(in: run)
        let save = try await run.layerControl(
            named: "Save",
            "the editor's Save button"
        )
        try await EditorFixture.pressSave(save, in: run)
        _ = try await run.layerElement("Delete track data?")
        return try #require(editor.attachedSheet)
    }

}
