import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person opens what a track's menu offers on an album's page: its
/// Credits, Save as…, New playlist… and, when the playlists could not be read,
/// Details…, and picks a format in the panel that Save as… opens. The work
/// page's tests open a work from the Credits. The tests that stay on the page
/// open it alone over a fake core, and the test that uses the New playlist
/// sheet's Cancel opens it in a window of the running app. Each test checks
/// what the app then shows, and each view's work against its budget.
///
/// Spec, §2.4, *A track's credits*: each track's menu offers Credits, a
/// popover titled with the track's title and number; §5.3 and §9.7, the track
/// menu.
@MainActor
@Suite("A track's menu on an album's page", .serialized)
struct AlbumPageTrackMenuTests {
    @Test("Credits shows the track's title, number and work")
    func creditsShowsTheTracksCredits() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(
                    .albumDetail(.showTrackCredits)
                ) {
                    try await run.openCredits(at: row.center)
                }
                let work = try await run.layerElement(PageAlbum.work)
                let words = try run.layerWords(in: work.window)
                for expected in [
                    PageAlbum.track, "Track 1", PageAlbum.composer,
                ] {
                    #expect(
                        words.contains { $0.contains(expected) },
                        "the popover does not show \(expected): \(words)"
                    )
                }
                #expect(
                    run.calls("trackCredits.setId")
                        == [PageAlbum.trackId(0)]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("New playlist… in Add to playlist opens the sheet for a new one")
    func newPlaylistOpensTheSheet() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(
                    .queueAndPlaylists(.newPlaylistWithTrack)
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("New playlist…")
                }
                let sheet = try #require(run.window.attachedSheet)
                let words = try run.layerWords(in: sheet)
                #expect(
                    words.contains { $0.contains("Who sees it") },
                    "\(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Details… in Add to playlist shows why the read failed")
    func playlistReadDetailsShowsTheCause() async throws {
        let playlists = FakePlaylistState()
        let failure = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "Test read failure"
        )
        playlists.failAddTargetsReads(with: failure)
        let cause = try #require(DisplayError(failure)).line
        try await PageAlbum.open(playlists: playlists) { run in
            try await run.withKeyFocus {
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(
                    .queueAndPlaylists(.showPlaylistReadFailure)
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Add to playlist")
                    try await run.chooseInMenu("Details…")
                }
                let alert = try #require(
                    run.questionPanel,
                    "Details… showed no alert"
                )
                let words = try run.alertWords(in: alert)
                #expect(
                    words.contains("Could not read your library"),
                    "\(words)"
                )
                #expect(
                    words.contains("\(cause)\n\nTest read failure"),
                    "\(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Cancel closes the New playlist sheet, which stays closed")
    func cancellingTheNewPlaylist() async throws {
        try await WindowAlbum.open { run, _ in
            try await run.openPage(of: PageAlbum.title)
            let row = try await run.pageText(PageAlbum.track)
            try await run.withKeyFocus {
                try run.rightClick(at: row.center)
                try await run.chooseInMenu("Add to playlist")
                try await run.chooseInMenu("New playlist…")
                let cancel = try await run.layerControl(
                    named: "Cancel",
                    "Cancel"
                )
                let over = try await run.overBudget(
                    .queueAndPlaylists(.cancelNewPlaylist)
                ) {
                    try run.press(cancel)
                }
                #expect(run.window.attachedSheet == nil)
                // Another field takes the keyboard, which ends the editing of
                // the sheet's name field.
                try await run.focusSearchField()
                try await run.settled()
                #expect(run.window.attachedSheet == nil)
                #expect(run.calls("createOfPicked").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

// MARK: Save as…

extension AlbumPageTrackMenuTests {
    @Test("Save as… opens the save panel with the track's name")
    func saveAsOpensTheSavePanel() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                let row = try run.textFrame(PageAlbum.track)
                let asked = run.panels
                let over = try await run.overBudget(.albumDetail(.saveTrackAs))
                {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Save as…")
                }
                let name = asked.shown?.name
                #expect(
                    name?.contains(PageAlbum.track) == true,
                    "\(name ?? "")"
                )
                #expect(
                    run.calls("saveTrackSuggestedName")
                        == [PageAlbum.trackId(0)]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A track's save that fails after the page closes shows Export failed")
    func closingThePageLeavesTheTrackSaving() async throws {
        let shown = AlbumPageScreen.Shown()
        try await PageAlbum.open(shown: shown) { run in
            try await run.withKeyFocus {
                run.app.handle.fakeTransfers.saveTrackError.change {
                    $0 = Self.refusal
                }
                run.app.line.hold(call: "saveTrack")
                run.panels.answer = .save
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(
                    .leaving(.closeAlbumPageWhileSavingTrack)
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Save as…")
                    try await run.settled("the track to save") {
                        !run.calls("saveTrack").isEmpty
                    }
                    shown.isShown = false
                    try await run.settled("the page to close") {
                        shown.hasClosed
                    }
                    #expect(
                        run.app.line.handOnHeld(call: "saveTrack"),
                        "Closing the page ended the save"
                    )
                }
                try expectExportFailed(run)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A track name that fails to read shows why and opens no save panel")
    func aFailedNameReadShowsNoSheet() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                run.app.handle.fakeTransfers.suggestedNameError.change {
                    $0 = Self.refusal
                }
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(
                    .albumDetail(.refuseTrackSaveName)
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Save as…")
                }
                try expectExportFailed(run)
                #expect(run.panels.shown == nil)
                #expect(
                    run.calls("saveTrackSuggestedName")
                        == [PageAlbum.trackId(0)]
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A track's save that fails shows Export failed")
    func aFailedWriteIsReported() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                run.app.handle.fakeTransfers.saveTrackError.change {
                    $0 = Self.refusal
                }
                run.panels.answer = .save
                let row = try run.textFrame(PageAlbum.track)
                let over = try await run.overBudget(
                    .albumDetail(.refuseTrackSave)
                ) {
                    try run.rightClick(at: row.center)
                    try await run.chooseInMenu("Save as…")
                }
                try expectExportFailed(run)
                #expect(run.calls("saveTrack") == [PageAlbum.trackId(0)])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Another format in the save panel keeps the typed name")
    func saveKeepsStemThroughPresetChange() async throws {
        try await PageAlbum.open { run in
            try await run.withKeyFocus {
                var saving = LibrarySessionSeed.fake.saving
                saving.savePresets.append(
                    BridgeSavePreset(
                        id: "mp3",
                        name: "MP3",
                        codec: .mp3(bitrateKbps: 320)
                    )
                )
                saving.canDeleteSavePreset = true
                run.app.handle.fakeSettings.startWith(saving)
                run.panels.staysOpen = true
                let row = try run.textFrame(PageAlbum.track)
                try run.rightClick(at: row.center)
                try await run.chooseInMenu("Save as…")
                try await run.settled("the save panel to open") {
                    run.panels.open != nil
                }
                let panel = try #require(run.panels.open).panel
                defer { run.panels.answerOpen() }
                let accessory = try #require(panel.accessoryView)
                let formats = try #require(
                    accessory.firstDescendant(ofType: NSPopUpButton.self)
                )
                // The person types a name of their own over the suggested one.
                panel.nameFieldStringValue = "Harbor mix.flac"
                let over = try await run.overBudget(
                    .albumDetail(.changeSavePanelFormat),
                    settling: "the name to take MP3's extension",
                    until: { panel.nameFieldStringValue == "Harbor mix.mp3" }
                ) {
                    formats.selectItem(withTitle: "MP3")
                    formats.sendAction(formats.action, to: formats.target)
                }
                #expect(run.calls("saveChoice.select") == ["mp3"])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// What core refuses a save, or the read of its name, with.
    private static let refusal = BridgeError.Diagnostic(
        category: .config,
        detail: "Test save refusal"
    )

    /// Expects the alert that says the save failed, and why.
    private func expectExportFailed(_ run: HarnessWindow) throws {
        let alert = try #require(
            run.questionPanel,
            "The failed save showed no alert"
        )
        let words = try run.alertWords(in: alert)
        #expect(words.contains("Export failed"), "\(words)")
        let cause = try #require(DisplayError(Self.refusal)).line
        #expect(words.contains { $0.contains(cause) }, "\(words)")
    }
}
