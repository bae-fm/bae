import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport

/// The main menu's commands for the open library, which the primary
/// window's controller takes: disabled without the library, and enabled and
/// checked from what it holds when AppKit asks.
@MainActor
@Suite("Library menu commands")
struct LibraryMenuCommandsTests {
    @Test("a library's commands are disabled without its library")
    func libraryCommandsNeedTheLibrary() throws {
        let menu = try #require(NSApp.mainMenu)
        let controller = MainWindowController(
            appDelegate: AppDelegate(runtime: .testHost),
            library: { nil },
            onClose: {}
        )
        for action in [
            "playPause:", "closeLibrary:", "importFolder:", "renameLibrary:",
            "chooseLibraryBrowserMode:", "fullWidthLibrary:", "focusSearch:",
            "goToNowPlaying:", "chooseRepeatMode:", "shuffleLibrary:",
        ] {
            #expect(
                !controller.validateMenuItem(try MenuLookup.item(menu, action)),
                "\(action)"
            )
        }
    }

    @Test("a library's commands are enabled and checked from what it holds")
    func libraryCommandsFollowTheLibrary() async throws {
        let target = try await GridHost.library()
        try await GridHost.alone { try await commandsFollow(target) }
    }

    private func commandsFollow(_ target: MainAppMenuTarget) async throws {
        let menu = try #require(NSApp.mainMenu)
        // A delegate of its own, so that the screen the test changes at the
        // end is not the running app's.
        let delegate = AppDelegate(runtime: .testHost)
        // Nothing plays in the library, so its queue status is the idle one
        // that `showSettings` writes, and the defer restores everything the
        // test changes in the shared store.
        let store = target.playbackStore
        let settings = store.settings
        #expect(store.queueContext == nil && store.queueIsEmpty)
        #expect(store.upNextCount == 0 && !store.shuffled)
        let mode = target.uiStore.libraryBrowserMode
        defer {
            if let settings {
                store.showSettings(
                    volume: settings.volume,
                    isMuted: settings.isMuted,
                    repeatMode: settings.repeatMode
                )
            }
            target.uiStore.setLibraryBrowserMode(mode)
        }
        let controller = MainWindowController(
            appDelegate: delegate,
            library: { target },
            onClose: {}
        )
        let valid = { try Self.valid($0, controller, menu) }

        #expect(try valid("playPause:"))
        #expect(try valid("closeLibrary:"))
        #expect(
            try valid("renameLibrary:") == target.membershipStore.selfIsAdmin,
            "only an admin renames"
        )
        #expect(try !valid("goToNowPlaying:"), "nothing is playing")

        // The library's 40 albums are counted.
        try await Wait.until { target.libraryBrowseSession.canShuffle == true }
        #expect(try valid("shuffleLibrary:"))

        let config = target.configStore.config
        let fullWidth = try MenuLookup.item(menu, "fullWidthLibrary:")
        #expect(controller.validateMenuItem(fullWidth))
        #expect(fullWidth.state == (config.libraryFullWidth ? .on : .off))
        let pause = try MenuLookup.item(menu, "pauseBetweenSides:")
        #expect(controller.validateMenuItem(pause))
        #expect(pause.state == (config.pauseBetweenSides ? .on : .off))

        try checkPlaybackCommands(target, controller: controller, menu: menu)
        try checkBrowserAndSearch(
            target,
            controller: controller,
            delegate: delegate,
            menu: menu
        )
    }

    private static func valid(
        _ action: String,
        _ controller: MainWindowController,
        _ menu: NSMenu
    ) throws -> Bool {
        controller.validateMenuItem(try MenuLookup.item(menu, action))
    }

    private func checkPlaybackCommands(
        _ target: MainAppMenuTarget,
        controller: MainWindowController,
        menu: NSMenu
    ) throws {
        let valid = { try Self.valid($0, controller, menu) }
        let repeatModes = MenuLookup.items(menu, "chooseRepeatMode:")
        target.playbackStore.showSettings(
            volume: 1,
            isMuted: false,
            repeatMode: .off
        )
        for item in repeatModes {
            #expect(controller.validateMenuItem(item))
        }
        #expect(repeatModes.map(\.state) == [.on, .off, .off])
        target.playbackStore.showSettings(
            volume: 1,
            isMuted: false,
            repeatMode: .track
        )
        for item in repeatModes {
            #expect(controller.validateMenuItem(item))
        }
        #expect(repeatModes.map(\.state) == [.off, .off, .on])
        #expect(try valid("mute:"))
        #expect(try valid("cycleRepeatMode:"))
    }

    private func checkBrowserAndSearch(
        _ target: MainAppMenuTarget,
        controller: MainWindowController,
        delegate: AppDelegate,
        menu: NSMenu
    ) throws {
        let valid = { try Self.valid($0, controller, menu) }
        target.uiStore.setLibraryBrowserMode(.artists)
        let modes = MenuLookup.items(menu, "chooseLibraryBrowserMode:")
        for item in modes {
            #expect(controller.validateMenuItem(item))
        }
        #expect(modes.map(\.state) == [.off, .on, .off])

        // The title bar's search field shows only with the library.
        delegate.screen = .loading(.opening)
        #expect(try !valid("focusSearch:"))
        delegate.screen = .home
        #expect(try valid("focusSearch:"))
    }
}
