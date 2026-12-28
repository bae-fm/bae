import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import SettingsWindow
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The open library's session in the primary window.
@MainActor
@Suite("Library session")
struct LibrarySessionTests {
    private static let first = BridgeLibrary.fake(
        id: "first",
        name: "First fixture",
        isActive: true
    )
    private static let second = BridgeLibrary.fake(
        id: "second",
        name: "Second fixture"
    )

    /// Spec, §5.6: another library opens in place of the open one.
    @Test(
        "the open library has its own person and gives way in its window"
    )
    func librarySessionFollowsAProfileAndSwitchesInTheSameWindow() async throws
    {
        let host = FakeBridgeHost(libraries: [Self.first, Self.second])
        let wiring = Self.wiring(over: host)
        let noCamera: ScannerCamera = { _ in .unavailable }
        try await FakeWelcomeApp.with(
            host: host,
            wiring: wiring,
            scannerCamera: noCamera,
            openLocalHandle: wiring.openHandle
        ) { app in
            app.delegate.openLocalLibrary(id: Self.first.id)
            try await app.settle {
                try Self.shows("Album 01", in: app.window)
            }
            #expect(Self.person(in: app) == "Person of first")
            weak var first = try #require(app.delegate.appService)
            try await Self.switchToSecond(in: app)
            try await SnapshotTestSupport.untilReleased(
                "the first library's AppService"
            ) {
                first
            }
        }
    }

    @Test("bae opens a library with the saved choice to restore playback")
    func aLibraryOpensWithTheSavedRestoreChoice() async throws {
        let host = FakeBridgeHost(libraries: [Self.first])
        let wiring = Self.wiring(over: host)
        let openHandle = wiring.openHandle
        let openLocalHandle: FakeWelcomeApp.OpenHandle = {
            libraryId,
            restorePlayback,
            opening in
            host.line.record(
                "openLibrary",
                "\(libraryId), \(restorePlayback)"
            )
            return try openHandle(libraryId, restorePlayback, opening)
        }
        let noCamera: ScannerCamera = { _ in .unavailable }
        try await FakeWelcomeApp.with(
            host: host,
            wiring: wiring,
            scannerCamera: noCamera,
            openLocalHandle: openLocalHandle
        ) { app in
            app.delegate.restorePreferences.restoresPlaybackOnLaunch = true
            app.delegate.openLocalLibrary(id: Self.first.id)
            try await app.settle { app.libraryIsOpen }
            #expect(
                host.line.calls.all.filter { $0.name == "openLibrary" }
                    == [RecordedCall("openLibrary", "first, true")]
            )
        }
    }

    /// The wiring over `host`, whose libraries each have an album and a
    /// person of their own.
    private static func wiring(over host: FakeBridgeHost) -> HostWiring {
        let firstId = first.id
        return host.wiring(
            albums: { id in
                [.album(number: id == firstId ? 1 : 2, tracks: 1)]
            },
            members: { id in
                .fakeAlone(
                    BridgeMemberRef(
                        member: "member-1",
                        name: "Person of \(id)",
                        initials: "P",
                        avatarVersion: nil
                    )
                )
            }
        )
    }

    /// Picks the second library in File ▸ Open Library, which takes the first
    /// one's place in the window.
    private static func switchToSecond(in app: FakeWelcomeApp) async throws {
        app.counter.startInteraction()
        try app.delegate.chooseFromOpenLibrary(second.title)
        try await app.settle {
            try shows("Album 02", in: app.window)
        }
        WorkBudgets.expectWithin(
            .mainWindow(.switchToListedLibrary),
            counter: app.counter
        )
        #expect(try !shows("Album 01", in: app.window))
        #expect(person(in: app) == "Person of second")
        #expect(
            NSApp.windows.filter {
                $0.isVisible && $0.windowController is MainWindowController
            } == [app.window]
        )
        #expect(
            app.host.line.calls.all.filter { $0.name == "closeLibrary" }.count
                == 1
        )
    }

    /// The name of the person in the open library's session.
    private static func person(in app: FakeWelcomeApp) -> String? {
        app.delegate.appService?.mainAppMenuTarget.membershipStore
            .selfProfile?
            .name
    }

    private static func shows(_ words: String, in window: NSWindow) throws
        -> Bool
    {
        try AccessibilityTree.read(of: window, subject: "the primary window")
            .nodes
            .contains { node in
                node.namesAndValueWords.contains { $0.contains(words) }
            }
    }
}
