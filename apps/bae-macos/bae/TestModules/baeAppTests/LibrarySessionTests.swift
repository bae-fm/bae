import AppKit
import BaeKit
import BaeKitServices
import FakeCore
import Observation
import SettingsWindow
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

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
        "the open library follows the person's name and gives way in its window"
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
            try await Self.settle(app, over: host) {
                try Self.shows("Album 01", in: app.window)
            }
            weak let firstService = app.delegate.appService
            try await Self.renamePerson(in: app, over: host)
            try await Self.switchToSecond(in: app, over: host)
            try await Wait.until { firstService == nil }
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

    private static func settle(
        _ app: FakeWelcomeApp,
        over host: FakeBridgeHost,
        until condition: @MainActor () throws -> Bool
    ) async throws {
        try await Wait.untilSettled(
            window: app.window,
            fake: host.line,
            condition,
            libraryChange: { app.libraryChange }
        )
    }

    /// Renames the open library's person, whose new name shows once.
    private static func renamePerson(
        in app: FakeWelcomeApp,
        over host: FakeBridgeHost
    ) async throws {
        let people = try #require(app.delegate.appService)
            .mainAppMenuTarget.membershipStore
        #expect(people.selfProfile?.name == "Person of first")
        let names = ShownNames(of: people)
        let handle = try #require(host.openedHandle.value)
        let rename = Task {
            try await handle.settings().renameProfile(name: "Lena Marsh")
        }
        try await Wait.until {
            host.line.calls.all.contains(
                RecordedCall("renameProfile", "Lena Marsh")
            )
        }
        try await settle(app, over: host) {
            people.selfProfile?.name == "Lena Marsh"
        }
        try await rename.value
        #expect(names.all == ["Person of first", "Lena Marsh"])
    }

    /// Opens the second library, which takes the first one's place in the
    /// window.
    private static func switchToSecond(
        in app: FakeWelcomeApp,
        over host: FakeBridgeHost
    ) async throws {
        app.delegate.openLocalLibrary(id: second.id)
        try await settle(app, over: host) {
            try shows("Album 02", in: app.window)
        }
        #expect(try !shows("Album 01", in: app.window))
        #expect(
            app.delegate.appService?.mainAppMenuTarget.membershipStore
                .selfProfile?
                .name == "Person of second"
        )
        #expect(
            NSApp.windows.filter {
                $0.isVisible && $0.windowController is MainWindowController
            } == [app.window]
        )
        #expect(
            host.line.calls.all.filter { $0.name == "closeLibrary" }.count == 1
        )
    }

    private static func shows(_ words: String, in window: NSWindow) throws
        -> Bool
    {
        try AccessibilityTree.read(of: window, subject: "the primary window")
            .nodes
            .contains { node in
                (node.names + [node.valueWords].compactMap { $0 })
                    .contains { $0.contains(words) }
            }
    }
}

/// Each name the person of a library has had since it was made, in order.
@MainActor
private final class ShownNames {
    private(set) var all: [String] = []

    init(of people: MembershipStore) {
        follow(people)
    }

    private func follow(_ people: MembershipStore) {
        withObservationTracking {
            if let name = people.selfProfile?.name, name != all.last {
                all.append(name)
            }
        } onChange: { [weak self, weak people] in
            Task { @MainActor in
                guard let self, let people else { return }
                self.follow(people)
            }
        }
    }
}
