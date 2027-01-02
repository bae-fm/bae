import AppKit
import ApplicationServices
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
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
                .enterRestoreCode(warning: .restoreFromCloudWarning),
                named: "Enter restore code…",
                settings
            )
            let delegate = try #require(settings.delegate)
            let before = settings.app.line.calls.all.count
            let over = try await settings.screen.overBudget(
                .syncPage(.enterRestoreCode),
                settling: "the restore screen to open",
                until: {
                    if case .restoreRequired = delegate.screen {
                        true
                    }
                    else {
                        false
                    }
                }
            ) {
                try settings.click(enter)
            }
            #expect(over == [])
            #expect(
                try settings.nodes(in: main)
                    .contains { $0.textWords == "Restore this library" }
            )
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

    @Test(
        "The restore screen says where it loads the library from",
        arguments: [
            (BridgeMessage.restoreFromCloudWarning, "the cloud"),
            (
                BridgeMessage(
                    key: "core.sync.restore_device.warning_from_computer",
                    args: [
                        BridgeMessageArg(name: "computer", value: "Studio Mac")
                    ]
                ),
                "Studio Mac"
            ),
            (
                BridgeMessage(
                    key: "core.sync.restore_device.warning_from_shared_copy",
                    args: []
                ),
                "the shared copy"
            ),
        ]
    )
    func restoreScreenNamesWhereTheLibraryIsStored(
        warning: BridgeMessage,
        place: String
    ) async throws {
        try await Self.open(withMainWindow: true) { settings in
            let main = try #require(settings.main)
            let enter = try await Self.offerFix(
                .enterRestoreCode(warning: warning),
                named: "Enter restore code…",
                settings
            )
            try settings.click(enter)
            try await settings.settled("the restore screen to open") {
                try settings.nodes(in: main)
                    .contains { $0.textWords == "Restore this library" }
            }
            let line =
                "Restoring loads the library from \(place) again with your current restore code, and discards edits on this device that have not synced."
            #expect(try settings.says(line, in: main))
        }
    }

    @Test("Back on the restore screen opens the library again")
    func backFromTheRestoreScreenOpensTheLibraryAgain() async throws {
        try await Self.open(withMainWindow: true) { settings in
            let main = try #require(settings.main)
            let enter = try await Self.offerFix(
                .enterRestoreCode(warning: .restoreFromCloudWarning),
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
            let delegate = try #require(settings.delegate)
            let over = try await settings.screen.overBudget(
                .syncPage(.leaveRestoreScreen),
                settling: "the library to open",
                until: { Self.showsTheLibrary(delegate) }
            ) {
                try settings.click(back, in: main)
            }
            #expect(over == [])
            #expect(try !settings.says("No library loaded"))
            #expect(settings.app.host.openedHandle.value != nil)
            #expect(try !settings.says("Restore this library", in: main))
        }
    }

    @Test(
        "Reset from cloud… and its confirmation close the library, reset it, and show it again"
    )
    func resetFromCloudClosesTheLibraryBeforeItResets() async throws {
        try await Self.open(withMainWindow: true) { settings in
            let main = try #require(settings.main)
            let reset = try await Self.offerReset(settings)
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
                let delegate = try #require(settings.delegate)
                let before = settings.app.line.calls.all.count
                let over = try await settings.screen.overBudget(
                    .syncPage(.resetFromCloud),
                    settling: "the library to open again",
                    focusing: question,
                    until: { Self.showsTheLibrary(delegate) }
                ) {
                    confirm.performClick(nil)
                }
                #expect(over == [])
                #expect(try !settings.says("No library loaded"))
                let order = settings.app.line.calls.all.dropFirst(before)
                    .map(\.name)
                    .filter {
                        ["closeLibrary", "resetDevice"].contains($0)
                    }
                #expect(order == ["closeLibrary", "resetDevice"])
                #expect(try !settings.says(replaced, in: main))
                #expect(main.attachedSheet == nil)
            }
        }
    }

    /// Whether the main window shows the open library.
    private static func showsTheLibrary(_ delegate: AppDelegate) -> Bool {
        if case .home = delegate.screen {
            delegate.hasShell
        }
        else {
            false
        }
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

    /// Has the open Sync page offer a reset after which core opens the library
    /// again, and returns its button.
    private static func offerReset(
        _ settings: SettingsInteractionWindow
    ) async throws -> AccessibilityTree.Node {
        let libraryId = settings.app.service.libraryId
        settings.app.host.bootstrapResult.change {
            [line = settings.app.line] in
            $0 = .prepared(
                prepared: BridgePreparedLibrary(
                    library: FakeOpenedLibrary(id: libraryId, line: line),
                    warning: nil
                )
            )
        }
        return try await offerFix(
            .resetDevice(
                cause: .replaced,
                from: .cloud,
                words: bridgeResetWords(from: .cloud).offer
            ),
            named: "Reset from cloud…",
            settings
        )
    }
}
