import AppKit
import BaeKit
import SwiftUI
import Testing

@testable import bae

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
        let settings = target.playbackStore.settings
        let mode = target.uiStore.libraryBrowserMode
        defer {
            target.playbackStore.settings = settings
            target.uiStore.setLibraryBrowserMode(mode)
        }
        let controller = MainWindowController(
            appDelegate: delegate,
            library: { target },
            onClose: {}
        )
        func valid(_ action: String) throws -> Bool {
            controller.validateMenuItem(try MenuLookup.item(menu, action))
        }

        #expect(try valid("playPause:"))
        #expect(try valid("closeLibrary:"))
        #expect(
            try valid("renameLibrary:") == target.membershipStore.selfIsAdmin,
            "only an admin renames"
        )
        #expect(try !valid("goToNowPlaying:"), "nothing is playing")

        // The library's 40 albums are counted.
        target.libraryBrowseSession.start()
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

    private func checkPlaybackCommands(
        _ target: MainAppMenuTarget,
        controller: MainWindowController,
        menu: NSMenu
    ) throws {
        func valid(_ action: String) throws -> Bool {
            controller.validateMenuItem(try MenuLookup.item(menu, action))
        }
        // Before core says how playback is set, no repeat mode is checked
        // and mute and the repeat step, which go from the current value, are
        // off. The app has heard from core by now, so the settings are taken
        // away, and put back after.
        target.playbackStore.settings = nil
        let repeatModes = MenuLookup.items(menu, "chooseRepeatMode:")
        for item in repeatModes {
            #expect(controller.validateMenuItem(item))
        }
        #expect(repeatModes.map(\.state) == [.off, .off, .off])
        #expect(try !valid("mute:"))
        #expect(try !valid("cycleRepeatMode:"))

        target.playbackStore.settings = PlaybackSettings(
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
        func valid(_ action: String) throws -> Bool {
            controller.validateMenuItem(try MenuLookup.item(menu, action))
        }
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
