import AppKit
import ApplicationServices
import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The interactions of Settings' Library pane for a library with no storage,
/// on a fake core: the pane says "Not synced", and a click on *Rename…* asks
/// the library's window to rename, a click on *Set up a cloud home…* opens the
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
    @Test("Clicking Rename… asks to rename the library")
    func renameAsksToRenameTheLibrary() async throws {
        let asked = Asked()
        try await SettingsInteractionWindow.open(
            .library,
            onRenameLibrary: { asked.times += 1 },
            prepare: { $0.handle.fakeSettings.libraryName = "Home" },
            body: { settings in
                try settings.expectText("Home")
                let rename = try settings.control(
                    "Rename…",
                    role: kAXButtonRole
                )
                try await settings.interact(.openRenameLibrary) {
                    try settings.click(rename)
                } check: {
                    #expect(asked.times == 1)
                }
            }
        )
    }

    @Test("Clicking Rename in the Rename library sheet commits the typed name")
    func renameCommitsTheTypedName() async throws {
        let committed = Committed()
        try await GridHost.alone {
            try await FakeApp.with(albums: []) { app in
                let counter = ViewWorkCounter()
                let sheet = RenameSheetHost(
                    name: "Home",
                    onCommit: { committed.names.append($0) }
                )
                let content = app.service.installEnvironment(sheet)
                    .environment(\.viewWorkCounter, counter)
                    .modalWindows(app.modalWindows)
                let controller = HostingWindowController(
                    content: content,
                    contentSize: NSSize(width: 460, height: 360),
                    sizing: [.minSize, .maxSize],
                    bridging: [],
                    configureWindow: { $0.title = "Rename library" },
                    onClose: {}
                )
                let window = try #require(controller.window)
                defer {
                    window.close()
                    window.contentViewController = nil
                }
                let host = try #require(window.contentView)
                try await SettingsInteractionWindow.showOnDisplay(window)
                let settings = SettingsInteractionWindow(
                    window: window,
                    host: host,
                    app: app,
                    counter: counter
                )
                try await settings.settled()
                try settings.expectText("Rename library")
                try settings.expectText(
                    "Everyone in the library sees this name."
                )
                let field = try settings.control(
                    "New name",
                    role: kAXTextFieldRole
                )
                guard case .text(let shown) = field.value else {
                    Issue.record("The New name field has no value")
                    return
                }
                #expect(shown == "Home")
                try settings.type("Renamed", into: field)
                try await settings.settled()
                let rename = try settings.control(
                    "Rename",
                    role: kAXButtonRole
                )
                try await settings.interact(.renameLibrary) {
                    try settings.click(rename)
                } check: {
                    #expect(committed.names == ["Renamed"])
                }
            }
        }
    }

    @Test("Clicking Set up a cloud home… opens the setup sheet")
    func setUpCloudHomeOpensTheSheet() async throws {
        try await SettingsInteractionWindow.open(.library) { settings in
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
                #expect(words.contains("Cancel"), "the sheet lists \(words)")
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
                try await settings.choose(
                    "Heart",
                    in: popUp,
                    interaction,
                    calls: [call]
                )
            }
        )
    }
}

@MainActor
private final class Asked {
    var times = 0
}

@MainActor
private final class Committed {
    var names: [String] = []
}

/// The Rename library sheet over a name the test gives, as the library's
/// window shows it.
private struct RenameSheetHost: View {
    @State
    private var state: RenameLibrarySheetState
    let onCommit: (String) -> Void

    init(name: String, onCommit: @escaping (String) -> Void) {
        _state = State(
            initialValue: RenameLibrarySheetState(id: "library", newName: name)
        )
        self.onCommit = onCommit
    }

    var body: some View {
        RenameLibrarySheet(state: $state, onCancel: {}, onCommit: onCommit)
    }
}
