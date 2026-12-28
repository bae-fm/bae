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

/// Spec, §4.7: the Settings window's Storage pane, what this Mac keeps and
/// what the person can do about it.
@MainActor
@Suite("Storage settings interactions")
struct StorageSettingsInteractionTests {
    @Test("Clear cache asks core to clear the cache")
    func clearCacheClearsTheCache() async throws {
        try await Self.open { settings in
            var cleared = BridgeDeviceStorage.fakeUsual()
            cleared.cache = 0
            cleared.canClearCache = false
            try await settings.reveal("Clear cache", role: kAXButtonRole)
            let button = try settings.control(
                "Clear cache",
                role: kAXButtonRole
            )
            try await settings.interact(
                .settings(.clearStorageCache),
                calls: [RecordedCall("clearCache")]
            ) {
                try settings.click(button)
                settings.app.handle.fakeSettings.setDeviceStorage(cleared)
            } check: {
                let after = try settings.control(
                    "Clear cache",
                    role: kAXButtonRole
                )
                #expect(!after.enabled)
            }
        }
    }

    @Test("Choosing 50 GB in Keep up to sets the cache limit")
    func choosingACacheLimitSetsIt() async throws {
        try await Self.open { settings in
            var limited = BridgeDeviceStorage.fakeUsual()
            limited.cacheLimit = try #require(
                limited.cacheLimits.first { $0.choice == .gb50 }
            )
            try await settings.reveal("Keep up to", role: kAXPopUpButtonRole)
            let popUp = try settings.control(
                "Keep up to",
                role: kAXPopUpButtonRole
            )
            try await settings.withKeyFocus {
                try await settings.interact(
                    .settings(.chooseStorageCacheLimit),
                    calls: [RecordedCall("setCacheLimit", "gb50")]
                ) {
                    try settings.click(popUp)
                    try await settings.settled("the menu to open") {
                        OpenMenu.line("50 GB") != nil
                    }
                    try OpenMenu.press("50 GB")
                    settings.app.handle.fakeSettings.setDeviceStorage(limited)
                } check: {
                    try settings.expectChoice("50 GB", in: "Keep up to")
                }
            }
        }
    }

    @Test("Turning Ask before unpinning off saves the choice")
    func turningOffAskBeforeUnpinningSavesIt() async throws {
        try await Self.open { settings in
            try await settings.reveal(
                "Ask before unpinning",
                role: kAXCheckBoxRole
            )
            try await settings.changeSwitch(
                "Ask before unpinning",
                to: false,
                .settings(.toggleAskBeforeUnpinning),
                calls: [RecordedCall("setAskBeforeUnpinning", "false")]
            )
        }
    }

    @Test("Delete… asks before deleting the old library")
    func deleteAsksFirst() async throws {
        try await Self.open(beforeReset: true) { settings in
            try await settings.reveal("Delete…", role: kAXButtonRole)
            let button = try settings.control("Delete…", role: kAXButtonRole)
            try await settings.withKeyFocus {
                try await settings.interact(.welcome(.askToDeleteBeforeReset)) {
                    try settings.click(button)
                } check: {
                    let sheet = try #require(settings.window.attachedSheet)
                    try settings.expectText(
                        "Delete the old library?",
                        in: sheet
                    )
                }
            }
        }
    }

    @Test("Cancel in the question keeps the old library")
    func cancelKeepsTheOldLibrary() async throws {
        try await Self.open(beforeReset: true) { settings in
            try await settings.reveal("Delete…", role: kAXButtonRole)
            try await settings.withKeyFocus {
                let sheet = try await Self.ask(settings)
                let cancel = try settings.control(
                    "Cancel",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(.welcome(.cancelDeleteBeforeReset))
                {
                    try settings.click(cancel, in: sheet)
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                    _ = try settings.control("Delete…", role: kAXButtonRole)
                }
            }
        }
    }

    @Test("Delete in the question deletes the old library")
    func confirmingDeletesTheOldLibrary() async throws {
        try await Self.open(beforeReset: true) { settings in
            try await settings.reveal("Delete…", role: kAXButtonRole)
            try await settings.withKeyFocus {
                let sheet = try await Self.ask(settings)
                let confirm = try settings.control(
                    "Delete",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interact(
                    .welcome(.confirmDeleteBeforeReset),
                    calls: [RecordedCall("deleteDataFromBeforeReset")]
                ) {
                    try settings.click(confirm, in: sheet)
                    settings.app.handle.fakeSettings.setDeviceStorage(
                        .fakeUsual()
                    )
                } check: {
                    #expect(settings.window.attachedSheet == nil)
                    let words = try settings.nodes().compactMap(\.textWords)
                    #expect(!words.contains("Old library"), "\(words)")
                }
            }
        }
    }

    @Test(
        "The row stays, with a ring in place of Delete…, while the deletion runs"
    )
    func theRowStaysWhileTheDeletionRuns() async throws {
        try await Self.open(beforeReset: true) { settings in
            try await settings.reveal("Delete…", role: kAXButtonRole)
            try await settings.withKeyFocus {
                let sheet = try await Self.ask(settings)
                let confirm = try settings.control(
                    "Delete",
                    role: kAXButtonRole,
                    in: sheet
                )
                try await settings.interactHolding(
                    .welcome(.confirmDeleteBeforeReset),
                    call: RecordedCall("deleteDataFromBeforeReset")
                ) {
                    try settings.click(confirm, in: sheet)
                    // The measurement stops counting the old library as its
                    // deletion starts.
                    settings.app.handle.fakeSettings.setDeviceStorage(
                        .fakeUsual()
                    )
                } whileHeld: {
                    let words = try settings.nodes().compactMap(\.textWords)
                    #expect(words.contains("Old library"), "\(words)")
                    let buttons = try settings.nodes().compactMap(\.controlName)
                    #expect(!buttons.contains("Delete…"), "\(buttons)")
                } check: {
                    let words = try settings.nodes().compactMap(\.textWords)
                    #expect(!words.contains("Old library"), "\(words)")
                }
            }
        }
    }

    @Test("Retry reads the storage again after a failure")
    func retryReadsTheStorageAgain() async throws {
        try await Self.open { settings in
            settings.app.handle.fakeSettings.failDeviceStorage(
                BridgeError.Diagnostic(
                    category: .databaseBusy,
                    detail: "The storage cannot be read."
                )
            )
            try await settings.settled("Retry to show") {
                try settings.nodes().contains { $0.controlName == "Retry" }
            }
            let retry = try settings.control("Retry", role: kAXButtonRole)
            // The failed read ends as the new one starts.
            try await settings.interact(
                .settings(.retryStorageRead),
                calls: [
                    RecordedCall("DeviceStorageSubscription.cancel"),
                    RecordedCall("DeviceStorageSubscription.cancel"),
                ]
            ) {
                try settings.click(retry)
            } check: {
                _ = try settings.control("Clear cache", role: kAXButtonRole)
            }
        }
    }

    /// Clicks Delete… and returns the sheet that asks.
    private static func ask(_ settings: SettingsInteractionWindow)
        async throws -> NSWindow
    {
        let button = try settings.control("Delete…", role: kAXButtonRole)
        try settings.click(button)
        return try await settings.screen.openSheet()
    }

    /// The Storage pane over a device that keeps the usual storage, with the
    /// library a reset left when `beforeReset`.
    private static func open(
        beforeReset: Bool = false,
        _ body: (SettingsInteractionWindow) async throws -> Void
    ) async throws {
        var config = BridgeConfig.fake()
        config.askBeforeUnpinning = true
        var storage = BridgeDeviceStorage.fakeUsual()
        if beforeReset { storage.beforeReset = 3_000_000_000 }
        try await SettingsInteractionWindow.open(
            .storage,
            config: config,
            prepare: { app in
                app.handle.fakeSettings.deviceStorage = storage
            },
            body: { settings in
                try await settings.settled("the storage to show") {
                    try settings.nodes()
                        .contains {
                            $0.controlName == "Clear cache"
                        }
                }
                try await body(settings)
            }
        )
    }
}
