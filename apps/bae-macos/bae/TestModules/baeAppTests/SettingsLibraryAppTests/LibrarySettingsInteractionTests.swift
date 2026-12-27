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

/// The interactions of Settings' Library pane on a fake core: *Rename…* opens
/// the Rename library sheet in the library's window, whose *Rename* renames
/// the library or says why core refused and whose *Cancel* is off while the
/// name saves; *Show in Finder* shows the library's folder; *Dismiss* takes an
/// ended admin change off a synced library's pane; *Set up a cloud home…*
/// opens the setup sheet of a library with no storage; and a choice in the
/// Albums or Tracks pop-up of Ratings asks core to change that system. Each
/// interaction counts the work of every view from the click until the app has
/// settled (§11.6).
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
                        .libraryPane(.openRenameLibrary),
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
                    let (main, sheet) = try await typeNewName(in: settings)
                    let commit = try settings.control(
                        "Rename",
                        role: kAXButtonRole,
                        in: sheet
                    )
                    try await settings.interact(
                        .libraryPane(.renameLibrary),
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
                try await settings.interact(
                    .settings(.showLibraryFolderRefused)
                ) {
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
                try await settings.interact(.libraryPane(.openCloudHomeSetup)) {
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
            .libraryPane(.chooseAlbumRatingSystem),
            call: RecordedCall("setRatingSystem", "albums, heart")
        )
    }

    @Test("Choosing Heart in the Tracks pop-up asks core to rate tracks so")
    func tracksPopUpAsksForHearts() async throws {
        try await choosingHeart(
            in: "Tracks",
            .libraryPane(.chooseTrackRatingSystem),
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

extension LibrarySettingsInteractionTests {
    /// What core refuses a write of this suite with.
    private static let refusal = BridgeError.Diagnostic(
        category: .config,
        detail: "Test write refusal"
    )

    /// A rename to Home that this Mac asked for, which the library has.
    private static let endedRename = BridgeAdminChanges(
        changes: [
            BridgeAdminChange(
                operation: 7,
                change: .renameLibrary(name: "Home"),
                state: .done
            )
        ],
        any: true
    )

    @Test("A refused rename says why in the open sheet and keeps the name")
    func aRefusedRenameShowsInTheOpenSheet() async throws {
        try await SettingsInteractionWindow.open(
            .library,
            withMainWindow: true,
            prepare: {
                $0.handle.fakeSettings.libraryName = "Home"
                $0.handle.fakeSettings.renameLibraryError.change {
                    $0 = Self.refusal
                }
            },
            body: { settings in
                try await settings.withKeyFocus {
                    let (main, sheet) = try await typeNewName(in: settings)
                    let commit = try settings.control(
                        "Rename",
                        role: kAXButtonRole,
                        in: sheet
                    )
                    try await settings.interact(
                        .libraryPane(.refuseRenameLibrary),
                        calls: [RecordedCall("renameLibrary", "Renamed")]
                    ) {
                        try settings.click(commit, in: sheet)
                    } check: {
                        #expect(main.attachedSheet === sheet)
                        let field = try settings.control(
                            "New name",
                            role: kAXTextFieldRole,
                            in: sheet
                        )
                        guard case .text(let shown) = field.value else {
                            Issue.record("The New name field has no value")
                            return
                        }
                        #expect(shown == "Renamed")
                        _ = try settings.control(
                            "Details",
                            role: kAXButtonRole,
                            in: sheet
                        )
                        #expect(main.attachedSheet?.attachedSheet == nil)
                    }
                }
            }
        )
    }

    @Test("Cancel leaves the Rename library sheet open while the name saves")
    func cancelDoesNothingWhileTheNameSaves() async throws {
        try await SettingsInteractionWindow.open(
            .library,
            withMainWindow: true,
            prepare: { $0.handle.fakeSettings.libraryName = "Home" },
            body: { settings in
                try await settings.withKeyFocus {
                    let (main, sheet) = try await typeNewName(in: settings)
                    let commit = try settings.control(
                        "Rename",
                        role: kAXButtonRole,
                        in: sheet
                    )
                    settings.app.line.hold(call: "renameLibrary")
                    try settings.click(commit, in: sheet)
                    try await settings.settled("the name to be saving") {
                        !settings.screen.calls("renameLibrary").isEmpty
                    }
                    let cancel = try settings.control(
                        "Cancel",
                        role: kAXButtonRole,
                        in: sheet
                    )
                    #expect(!cancel.enabled)
                    try await settings.interact(
                        .libraryPane(.cancelRenameWhileSaving)
                    ) {
                        try settings.click(cancel, in: sheet)
                    } check: {
                        #expect(main.attachedSheet === sheet)
                        try settings.expectText("Rename library", in: sheet)
                    }
                    settings.app.line.release(call: "renameLibrary")
                    try await settings.settled("the sheet to close") {
                        main.attachedSheet == nil
                    }
                }
            }
        )
    }

    @Test("Dismiss takes an ended admin change off the pane")
    func dismissTakesAnEndedChangeOffThePane() async throws {
        try await withEndedRename { settings in
            let dismiss = try settings.control(
                "Dismiss",
                role: kAXButtonRole
            )
            try await settings.interact(
                .libraryPane(.dismissLibraryAdminChange),
                calls: [RecordedCall("acknowledgeAdminChange", "7")]
            ) {
                try settings.click(dismiss)
            } check: {
                let words = try settings.nodes().compactMap(\.textWords)
                #expect(!words.contains("Changes from this Mac"), "\(words)")
            }
        }
    }

    @Test("A refused Dismiss keeps the ended change and says why")
    func aRefusedDismissShowsWhy() async throws {
        try await withEndedRename { settings in
            settings.app.handle.fakeSettings.acknowledgeAdminChangeError
                .change { $0 = Self.refusal }
            let dismiss = try settings.control(
                "Dismiss",
                role: kAXButtonRole
            )
            try await settings.interact(
                .libraryPane(.refuseDismissLibraryAdminChange),
                calls: [RecordedCall("acknowledgeAdminChange", "7")]
            ) {
                try settings.click(dismiss)
            } check: {
                try settings.expectText("Changes from this Mac")
                _ = try settings.control("Details", role: kAXButtonRole)
            }
        }
    }

    @Test("A failed read of the people keeps the admin changes")
    func aFailedPeopleReadKeepsTheAdminChanges() async throws {
        try await withEndedRename { settings in
            settings.app.handle.fakeSettings.failPeople(
                BridgeError.Diagnostic(
                    category: .network,
                    detail: "Fixture failure"
                )
            )
            try await settings.settled()
            try settings.expectLabel(containing: "People and devices")
            try settings.expectText("Changes from this Mac")
            try settings.expectLabel(
                containing: "Rename the library to Home"
            )
        }
    }

    @Test("Show in Finder shows the library's folder")
    func openFolderOpensTheLibraryFolder() async throws {
        try await SettingsInteractionWindow.open(.library) { settings in
            let show = try settings.control(
                "Show in Finder",
                role: kAXButtonRole
            )
            try await settings.interact(.libraryPane(.showLibraryFolder)) {
                try settings.click(show)
            } check: {
                #expect(
                    settings.panels.opened == [BridgeConfig.fake().libraryPath]
                )
                #expect(settings.window.attachedSheet == nil)
            }
        }
    }

    /// Opens the library's window, its Rename library sheet and types Renamed
    /// over the name there.
    private func typeNewName(
        in settings: SettingsInteractionWindow
    ) async throws -> (main: NSWindow, sheet: NSWindow) {
        let main = try #require(settings.main)
        let rename = try settings.control("Rename…", role: kAXButtonRole)
        try settings.click(rename)
        let sheet = try await settings.screen.openSheet(over: main)
        try await settings.settled()
        let field = try settings.control(
            "New name",
            role: kAXTextFieldRole,
            in: sheet
        )
        try settings.type("Renamed", into: field, in: sheet)
        try await settings.settled()
        return (main, sheet)
    }

    /// The Library pane of a library that syncs, showing the ended rename.
    private func withEndedRename(
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        try await SettingsInteractionWindow.open(
            .library,
            seed: .withStorage(.fakeS3()),
            restoreCode: .fake
        ) { settings in
            settings.app.handle.fakeSettings.deliverAdminChanges(
                Self.endedRename
            )
            try await settings.settled("the ended change to show") {
                try settings.nodes()
                    .contains { $0.textWords == "Changes from this Mac" }
            }
            try await body(settings)
        }
    }
}
