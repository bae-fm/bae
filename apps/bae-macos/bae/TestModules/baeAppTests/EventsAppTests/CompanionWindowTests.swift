import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §2.1: Settings and the Storage Manager are windows of their own
/// beside the primary one, each of which the app has once.
@MainActor
@Suite("Settings and Storage Manager windows", .serialized)
struct CompanionWindowTests {
    @Test("A closed Storage Manager reads no list")
    func aClosedStorageManagerReadsNoList() async throws {
        try await OpenApp.with { open in
            // The harness window keeps the content alive, so the test keeps
            // only the window that it closes.
            weak let window = try await open.openStorageManager().window
            #expect(Self.readsTheStorageList(open))

            try await open.count(.appLifecycle(.closeStorageManager)) {
                try #require(window).performClose(nil)
            } until: {
                !Self.readsTheStorageList(open)
            }

            #expect(open.delegate.storageManagerWindow == nil)
        }
    }

    @Test("A second request brings the open Storage Manager to the front")
    func aSecondRequestBringsTheOpenWindowToTheFront() async throws {
        try await OpenApp.with { open in
            let storage = try await open.openStorageManager()
            let controller = open.delegate.storageManagerWindow
            try await asApplicationDelegate(open.delegate) {
                try await KeyFocusScope.run(
                    open.main,
                    settle: {
                        try await open.settled { !open.main.isKeyWindow }
                    }
                ) {
                    #expect(!storage.window.isKeyWindow)

                    try await open.count(
                        .appLifecycle(.showOpenStorageManager)
                    ) {
                        try MenuLookup.choose(
                            "Storage Manager",
                            inMainMenu: "View"
                        )
                    } until: {
                        storage.window.isKeyWindow
                    }
                }
            }
            #expect(open.delegate.storageManagerWindow === controller)
            #expect(
                NSApp.windows.filter {
                    $0.isVisible
                        && $0.identifier
                            == ErrorAlertWindow.storageManager.identifier
                } == [storage.window]
            )
        }
    }

    @Test("A settings change that fails while its library closes says why")
    func aWriteThatFailsDuringTheCloseShowsInSettings() async throws {
        let gate = DispatchSemaphore(value: 0)
        defer { gate.signal() }
        try await OpenApp.with { handle in
            handle.fakeSettings.deviceStorage = .fakeUsual()
            handle.fakeSettings.clearCacheError.change {
                $0 = .Diagnostic(category: .config, detail: "Test refusal")
            }
            handle.closeGate.change { $0 = gate }
        } _: { open in
            let settings = try await open.openSettings()
            try settings.press("Storage")
            try await open.settled()
            try await settings.withKeyFocus {
                open.app.line.hold(call: "clearCache")
                try settings.press("Clear cache")
                try await Wait.until("the cache's clearing to reach the fake") {
                    !open.calls("clearCache").isEmpty
                }

                try await open.count(.appLifecycle(.failWriteDuringClose)) {
                    open.delegate.closeLibrary()
                    try await open.shows {
                        try open.words(of: settings.window)
                            .contains("No library loaded")
                    }
                    try #require(open.app.line.handOnHeld(call: "clearCache"))
                    try await open.shows {
                        settings.window.attachedSheet != nil
                    }
                    gate.signal()
                } until: {
                    open.delegate.appService == nil
                }

                try await settings.closeAlert(saying: "Test refusal")
            }
        }
    }

    @Test("Settings and the Storage Manager show the library a switch opens")
    func bothWindowsFollowASwitchOfLibrary() async throws {
        try await OpenApp.with { open in
            let settings = try await open.openSettings()
            let storage = try await open.openStorageManager()
            try settings.press("Library")
            try await open.settled()
            #expect(
                try open.words(of: storage.window)
                    .contains(OpenApp.firstRelease)
            )

            try await asApplicationDelegate(open.delegate) {
                let menu = open.delegate.openLibraryMenu.menu
                let item = try #require(
                    menu.item(withTitle: "Second Home"),
                    "Open Library lists \(menu.items.map(\.title))"
                )
                try await open.count(
                    .appLifecycle(.switchLibraryBesideSideWindows)
                ) {
                    menu.performActionForItem(at: menu.index(of: item))
                } until: {
                    open.delegate.appService?.libraryId == OpenApp.secondId
                }
            }

            let storageWords = try open.words(of: storage.window)
            #expect(!storageWords.contains(OpenApp.firstRelease))
            #expect(storageWords.contains(OpenApp.secondRelease))
            // The library that opens has its own page, which starts at
            // Appearance.
            #expect(
                try !open.words(of: settings.window).contains("Library folder")
            )
            try #require(open.app.host.openedHandle.value)
                .fakeSettings.takeLibraryName("Second Home")
            try await open.settled()
            try settings.press("Library")
            try await open.settled()
            let words = try open.words(of: settings.window)
            #expect(words.contains("Second Home"), "\(words)")
        }
    }

    @Test("Settings and the Storage Manager say no library as it closes")
    func bothWindowsSayNoLibraryAsItStartsToClose() async throws {
        let gate = DispatchSemaphore(value: 0)
        defer { gate.signal() }
        try await OpenApp.with { handle in
            handle.closeGate.change { $0 = gate }
        } _: { open in
            let settings = try await open.openSettings()
            let storage = try await open.openStorageManager()

            try await KeyFocusScope.run(
                open.main,
                settle: { try await open.settled { !open.main.isKeyWindow } }
            ) {
                try await open.count(
                    .appLifecycle(.closeLibraryBesideSideWindows)
                ) {
                    try MenuLookup.choose("Close Library", inMainMenu: "File")
                    // The close waits on the gate, so the library is still
                    // closing as both windows say that it is gone.
                    for window in [settings.window, storage.window] {
                        try await open.shows {
                            try open.words(of: window)
                                .contains("No library loaded")
                        }
                    }
                    #expect(open.delegate.appService != nil)
                    gate.signal()
                } until: {
                    open.delegate.appService == nil
                }
            }
        }
    }

    /// Whether the app reads the storage list's rows.
    private static func readsTheStorageList(_ open: OpenApp) -> Bool {
        open.app.line.openReads.contains {
            $0.subscription.name == "TransfersListViewSubscription"
                && $0.subscription.arguments.hasPrefix("storage ")
        }
    }
}
