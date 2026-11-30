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
        let menu = try #require(NSApp.mainMenu)
        let delegate = AppDelegate(runtime: .testHost)
        let target = Self.target(
            fullWidth: true,
            pauseBetweenSides: false,
            selfIsAdmin: false
        )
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
        #expect(try !valid("renameLibrary:"), "only an admin renames")
        #expect(try !valid("goToNowPlaying:"), "nothing is playing")

        // Not counted yet, then counted.
        #expect(try !valid("shuffleLibrary:"))
        target.libraryBrowseSession.start()
        try await Wait.until { target.libraryBrowseSession.canShuffle == true }
        #expect(try valid("shuffleLibrary:"))

        let fullWidth = try MenuLookup.item(menu, "fullWidthLibrary:")
        #expect(controller.validateMenuItem(fullWidth))
        #expect(fullWidth.state == .on)
        let pause = try MenuLookup.item(menu, "pauseBetweenSides:")
        #expect(controller.validateMenuItem(pause))
        #expect(pause.state == .off)

        // Before core says how playback is set, no repeat mode is checked
        // and mute and the repeat step, which go from the current value, are
        // off.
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

    private static func target(
        fullWidth: Bool,
        pauseBetweenSides: Bool,
        selfIsAdmin: Bool
    ) -> MainAppMenuTarget {
        let uiStore = UiStore()
        let rows = (0..<3)
            .map {
                let album = makeBridgeAlbum(id: "album-\($0)")
                return BridgeAlbumAppearance(
                    album: album,
                    primaryReleaseUnplayable: false,
                    displayArtistLine: album.artistLine
                )
            }
        return MainAppMenuTarget(
            playbackStore: PlaybackStore(),
            configStore: PreviewData.makeConfigStore(
                libraryFullWidth: fullWidth,
                pauseBetweenSides: pauseBetweenSides
            ),
            libraryBrowseSession: LibraryBrowseSession(
                library: Library(albumList: { _, _ in
                    .fixed(
                        rows,
                        answers: UnansweredCount(),
                        extra: .albumGrid(
                            canShuffle: true,
                            grouped: false,
                            everyCardShowsArtistLine: true
                        )
                    )
                }),
                uiStore: uiStore
            ),
            uiStore: uiStore,
            library: Library.stub(),
            playback: Playback.stub(),
            membershipStore: MembershipStore.stub(
                people: PreviewData.noPeople,
                selfIsAdmin: selfIsAdmin
            ),
            bugReports: .recording()
        )
    }
}
