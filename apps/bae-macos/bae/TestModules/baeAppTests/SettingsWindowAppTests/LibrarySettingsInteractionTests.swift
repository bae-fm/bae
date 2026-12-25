import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The interactions of Settings' Library pane for a library with no storage,
/// on a fake core: the pane says "Not synced", and a click on *Rename…* opens
/// the Rename library sheet in the library's window, a click on *Rename* in
/// the sheet renames the library, a click on *Set up a cloud home…* opens the
/// setup sheet, and a choice in the Albums or Tracks pop-up of Ratings asks
/// core to change that system. Each interaction counts the work of every view
/// from the click until the app has settled (§11.6).
///
/// Spec, §9.5: Library settings shows **Name** with *Rename…*, and for a
/// library with no storage **Sync** says "Not synced" and offers *Set up a
/// cloud home…*; for an admin **Ratings** follows with **Albums** and
/// **Tracks** pop-ups offering *Stars*, *Heart* and *None*; §5.1, *The
/// library's name*; §5.3, *Rating systems*.
@MainActor
@Suite("Library settings interactions")
struct LibrarySettingsInteractionTests {
    @Test("Clicking Rename… opens the Rename library sheet on the name")
    func renameOpensTheSheetOnTheName() async throws {
        try await SettingsInteractionWindow.open(
            .library,
            withMainWindow: true,
            prepare: { $0.handle.fakeSettings.libraryName = "Home" },
            body: { settings in
                try await settings.withKeyFocus {
                    try settings.expectText("Home")
                    let rename = try settings.control(
                        "Rename…",
                        role: kAXButtonRole
                    )
                    let main = try #require(settings.main)
                    try await settings.interact(
                        .openRenameLibrary,
                        calls: [RecordedCall("libraryName")]
                    ) {
                        try settings.click(rename)
                        try await settings.settled(
                            "the Rename library sheet to open"
                        ) {
                            main.attachedSheet?.isKeyWindow == true
                                && main.attachedSheet?.firstResponder
                                    is NSTextView
                        }
                    } check: {
                        let sheet = try #require(main.attachedSheet)
                        try settings.expectText("Rename library", in: sheet)
                        try settings.expectText(
                            "Everyone in the library sees this name.",
                            in: sheet
                        )
                        let field = try settings.control(
                            "New name",
                            role: kAXTextFieldRole,
                            in: sheet
                        )
                        guard case .text(let shown) = field.value else {
                            Issue.record("The New name field has no value")
                            return
                        }
                        #expect(shown == "Home")
                    }
                }
            }
        )
    }

    @Test("Clicking Rename in the Rename library sheet renames the library")
    func renameRenamesTheLibrary() async throws {
        try await SettingsInteractionWindow.open(
            .library,
            withMainWindow: true,
            prepare: { $0.handle.fakeSettings.libraryName = "Home" },
            body: { settings in
                try await settings.withKeyFocus {
                    let main = try #require(settings.main)
                    let rename = try settings.control(
                        "Rename…",
                        role: kAXButtonRole
                    )
                    try settings.click(rename)
                    try await Wait.untilSettled(
                        "the Rename library sheet to open",
                        window: main,
                        fake: settings.app.line
                    ) { main.attachedSheet != nil }
                    try await settings.settled()
                    let sheet = try #require(main.attachedSheet)
                    let field = try settings.control(
                        "New name",
                        role: kAXTextFieldRole,
                        in: sheet
                    )
                    try settings.type("Renamed", into: field, in: sheet)
                    try await settings.settled()
                    let commit = try settings.control(
                        "Rename",
                        role: kAXButtonRole,
                        in: sheet
                    )
                    try await settings.interact(
                        .renameLibrary,
                        calls: [
                            RecordedCall("renameLibrary", "Renamed"),
                            RecordedCall("listLibraries"),
                        ]
                    ) {
                        try settings.click(commit, in: sheet)
                        try await Wait.untilSettled(
                            "the Rename library sheet to close",
                            window: main,
                            fake: settings.app.line
                        ) { main.attachedSheet == nil }
                    } check: {
                        try settings.expectText("Renamed")
                    }
                }
            }
        )
    }

    @Test("Show in Finder says so when Finder does not show the folder")
    func aFolderThatDoesNotOpenShowsWhy() async throws {
        try await expectShowInFinder(
            failing: .failed,
            says: "Could not show the folder in Finder."
        )
    }

    @Test("Show in Finder says so when the folder is gone")
    func aFolderThatIsGoneShowsWhy() async throws {
        try await expectShowInFinder(
            failing: .missing,
            says: "The folder is no longer there."
        )
    }

    private func expectShowInFinder(
        failing failure: FinderError,
        says line: String
    ) async throws {
        try await SettingsInteractionWindow.open(.library) { settings in
            settings.panels.finderError = failure
            let show = try settings.control(
                "Show in Finder",
                role: kAXButtonRole
            )
            try await settings.withKeyFocus {
                try await settings.interact(.showLibraryFolderRefused) {
                    try settings.click(show)
                    try await settings.settled("the alert to open") {
                        settings.window.attachedSheet != nil
                    }
                } check: {
                    let alert = try #require(settings.window.attachedSheet)
                    try settings.expectLabel(containing: line, in: alert)
                    #expect(
                        settings.panels.opened
                            == [BridgeConfig.fake().libraryPath]
                    )
                }
            }
        }
    }

    @Test("Clicking Set up a cloud home… opens the setup sheet")
    func setUpCloudHomeOpensTheSheet() async throws {
        try await SettingsInteractionWindow.open(.library) { settings in
            try await settings.withKeyFocus {
                try settings.expectText("Not synced")
                let setUp = try settings.control(
                    "Set up a cloud home…",
                    role: kAXButtonRole
                )
                try await settings.interact(.openCloudHomeSetup) {
                    try settings.click(setUp)
                    try await Wait.untilSettled(
                        "the setup sheet to open",
                        window: settings.window,
                        fake: settings.app.line
                    ) { settings.window.attachedSheet != nil }
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    let words = try settings.nodes(in: sheet)
                        .compactMap { $0.textWords ?? $0.controlName }
                    #expect(
                        words.contains { $0.hasPrefix("Set up a cloud home") },
                        "the sheet lists \(words)"
                    )
                    #expect(
                        words.contains("Cancel"),
                        "the sheet lists \(words)"
                    )
                }
            }
        }
    }

    @Test("Choosing Heart in the Albums pop-up asks core to rate albums so")
    func albumsPopUpAsksForHearts() async throws {
        try await choosingHeart(
            in: "Albums",
            .chooseAlbumRatingSystem,
            call: RecordedCall("setRatingSystem", "albums, heart")
        )
    }

    @Test("Choosing Heart in the Tracks pop-up asks core to rate tracks so")
    func tracksPopUpAsksForHearts() async throws {
        try await choosingHeart(
            in: "Tracks",
            .chooseTrackRatingSystem,
            call: RecordedCall("setRatingSystem", "tracks, heart")
        )
    }

    private func choosingHeart(
        in popUp: String,
        _ interaction: Interaction,
        call: RecordedCall
    ) async throws {
        try await SettingsInteractionWindow.open(
            .library,
            prepare: {
                $0.handle.fakeSettings.ratingSystems = BridgeRatingSystems(
                    albums: .stars,
                    tracks: .stars,
                    canChange: true
                )
            },
            body: { settings in
                try await settings.reveal(popUp, role: kAXPopUpButtonRole)
                try settings.expectChoice("Stars", in: popUp)
                try await settings.withKeyFocus {
                    try await settings.choose(
                        "Heart",
                        in: popUp,
                        interaction,
                        calls: [call]
                    )
                }
            }
        )
    }
}
