import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeSettingsTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §6.4: the Sync page's fixes that close the library, *Enter restore
/// code…* and *Reset from cloud…*.
extension SyncPageInteractionTests {
    @Test(
        "Enter restore code… closes the library, the library's window asks for the code, and Settings says no library is loaded"
    )
    func aFixThatClosesTheLibraryTakesThePageWithIt() async throws {
        try await Self.open(withMainWindow: true) { settings in
            let main = try #require(settings.main)
            let enter = try await Self.offerFix(
                .enterRestoreCode,
                named: "Enter restore code…",
                settings
            )
            let before = settings.app.line.calls.all.count
            try await Self.countLibraryChange(
                .enterRestoreCode,
                settings,
                what: "the restore screen to open",
                until: {
                    try settings.nodes(in: main)
                        .contains { $0.textWords == "Restore this library" }
                }
            ) {
                try settings.click(enter)
            }
            // Core closes a library off the main thread, so the page's reads
            // end before or after the close reaches it.
            let calls = settings.app.line.calls.all.dropFirst(before)
                .filter { !$0.name.hasSuffix(".cancel") }
            #expect(
                calls == [
                    RecordedCall("previewStop"), RecordedCall("closeLibrary"),
                ]
            )
            try settings.expectText("No library loaded")
            let words = try Self.words(settings)
            #expect(!words.contains("Enter restore code…"))
        }
    }

    @Test("Back on the restore screen opens the library again")
    func backFromTheRestoreScreenOpensTheLibraryAgain() async throws {
        try await Self.open(withMainWindow: true) { settings in
            let main = try #require(settings.main)
            let enter = try await Self.offerFix(
                .enterRestoreCode,
                named: "Enter restore code…",
                settings
            )
            try settings.click(enter)
            try await settings.settled("the restore screen to open") {
                try settings.nodes(in: main)
                    .contains { $0.textWords == "Restore this library" }
            }
            let back = try settings.control(
                "Back",
                role: kAXButtonRole,
                in: main
            )
            try await Self.countLibraryChange(
                .leaveRestoreScreen,
                settings,
                what: "the library to open",
                until: { try Self.showsALibrary(settings) }
            ) {
                try settings.click(back, in: main)
            }
            #expect(settings.app.host.openedHandle.value != nil)
            let shown = try settings.nodes(in: main)
            #expect(
                !shown.contains { $0.textWords == "Restore this library" }
            )
        }
    }

    @Test(
        "Reset from cloud… and its confirmation close the library, reset it, and show it again"
    )
    func resetFromCloudClosesTheLibraryBeforeItResets() async throws {
        try await Self.open(withMainWindow: true) { settings in
            let main = try #require(settings.main)
            let libraryId = settings.app.service.libraryId
            settings.app.host.bootstrapResult.change {
                [line = settings.app.line] in
                $0 = .opened(
                    library: FakeOpenedLibrary(id: libraryId, line: line)
                )
            }
            let reset = try await Self.offerFix(
                .resetDevice(cause: .replaced),
                named: "Reset from cloud…",
                settings
            )
            let replaced =
                "Another copy of bae replaced this Mac in the library."
            try settings.click(reset)
            try await settings.settled("the reset screen to open") {
                try settings.nodes(in: main)
                    .contains { $0.textWords == replaced }
            }
            try await settings.withKeyFocus {
                try settings.click(
                    settings.control(
                        "Reset from cloud…",
                        role: kAXButtonRole,
                        in: main
                    ),
                    in: main
                )
                try await settings.settled("the question to show") {
                    main.attachedSheet != nil
                }
                let question = try #require(main.attachedSheet)
                let confirm = try settings.screen.button(
                    "Reset",
                    of: question
                )
                let before = settings.app.line.calls.all.count
                try await Self.countLibraryChange(
                    .resetFromCloud,
                    settings,
                    what: "the library to open again",
                    until: { try Self.showsALibrary(settings) }
                ) {
                    confirm.performClick(nil)
                }
                let order = settings.app.line.calls.all.dropFirst(before)
                    .map(\.name)
                    .filter {
                        ["closeLibrary", "confirmDeviceReset"].contains($0)
                    }
                #expect(order == ["closeLibrary", "confirmDeviceReset"])
                let shown = try settings.nodes(in: main)
                #expect(!shown.contains { $0.textWords == replaced })
                #expect(main.attachedSheet == nil)
            }
        }
    }

    /// Counts the work of `interaction`, which `input` starts, which closes
    /// or opens the library and which ends once `shows` holds. A close and an
    /// open make calls of their own, so each test checks those that matter to
    /// it.
    private static func countLibraryChange(
        _ interaction: SyncPageInteraction,
        _ settings: SettingsInteractionWindow,
        what: String,
        until shows: @MainActor () throws -> Bool,
        _ input: () throws -> Void
    ) async throws {
        try await settings.settled()
        try await settings.screen.counting(
            "\(interaction)",
            counter: settings.screen.viewWork
        ) {
            try input()
            try await settings.settled(what, shows)
        }
        WorkBudgets.expectWithin(
            .syncPage(interaction),
            counter: settings.screen.viewWork
        )
    }

    /// Whether the Settings window shows the panes of a library.
    private static func showsALibrary(_ settings: SettingsInteractionWindow)
        throws -> Bool
    {
        try !settings.nodes().contains { $0.textWords == "No library loaded" }
    }

    /// Has the open Sync page offer `fix`, and returns its button, named
    /// `name`. The fix arrives once the page is open, since the Library
    /// pane's button names the status that offers it.
    private static func offerFix(
        _ fix: BridgeSyncFix,
        named name: String,
        _ settings: SettingsInteractionWindow
    ) async throws -> AccessibilityTree.Node {
        settings.app.handle.deliverSyncStatus(status(offline(fix: fix)))
        try await settings.settled("\(name) to be offered") {
            try settings.nodes().contains { $0.controlName == name }
        }
        return try settings.control(name, role: kAXButtonRole)
    }
}
