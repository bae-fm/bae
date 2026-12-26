import AppKit
import BaeKit
import MacComponents
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import ImportConfirmation
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The banners above an import: what the library holds and why the import
/// failed.
@MainActor
@Suite("Import confirmation banners", .serialized)
struct ImportConfirmationBannersTests {
    private static let releaseHeld = "This release is already in your library"
    private static let albumHeld =
        "Another release of this album is in your library"

    private static let first = BridgeLibraryAlbumMatch(
        albumId: "first",
        albumTitle: "Low Tide Hours"
    )
    private static let second = BridgeLibraryAlbumMatch(
        albumId: "second",
        albumTitle: "Paper Lanterns"
    )

    private static let offline = BridgeError.Diagnostic(
        category: .network,
        detail: "offline"
    )
    private static let settings = BridgeError.Diagnostic(
        category: .config,
        detail: "settings"
    )

    /// What the presses asked for: `retry`, or the album to view.
    @MainActor
    private final class Asked {
        var ways: [String] = []
    }

    @Test("a release the library lacks says nothing")
    func aReleaseTheLibraryLacksSaysNothing() async throws {
        try await hosting(libraryStatus: .notHeld) { banners, _ in
            try await banners.settle()
            let words = try banners.words()
            #expect(!words.contains(Self.releaseHeld))
            #expect(!words.contains(Self.albumHeld))
            #expect(try !offers("View in library", in: banners))
        }
    }

    @Test("one album with this release views it")
    func oneAlbumWithThisReleaseViewsIt() async throws {
        try await oneAlbumViewsIt(
            .releaseHeld(albums: .one(album: Self.first)),
            saying: Self.releaseHeld
        )
    }

    @Test("one album with another release views it")
    func oneAlbumWithAnotherReleaseViewsIt() async throws {
        try await oneAlbumViewsIt(
            .albumHeld(albums: .one(album: Self.first)),
            saying: Self.albumHeld
        )
    }

    @Test(
        "several albums with this release open a menu",
        AppHost.foreground
    )
    func severalAlbumsWithThisReleaseOpenAMenu() async throws {
        try await severalAlbumsOpenAMenu(
            .releaseHeld(albums: .several(albums: [Self.first, Self.second])),
            saying: Self.releaseHeld
        )
    }

    @Test(
        "several albums with another release open a menu",
        AppHost.foreground
    )
    func severalAlbumsWithAnotherReleaseOpenAMenu() async throws {
        try await severalAlbumsOpenAMenu(
            .albumHeld(albums: .several(albums: [Self.first, Self.second])),
            saying: Self.albumHeld
        )
    }

    @Test("a stored failure shows before the run's, beside the pane's")
    func aStoredFailureShowsBeforeTheRunsBesideThePanes() async throws {
        let pane = "Couldn't save the edit"
        let stored = try #require(DisplayError(Self.offline)).line
        let running = try #require(DisplayError(Self.settings)).line
        let run = BridgeCandidateImportStatus.error(error: Self.settings)
        try await hosting(
            importStatus: run,
            error: DisplayError(line: pane),
            failure: Self.offline
        ) { banners, asked in
            try await banners.settle()
            let words = try banners.words()
            #expect(words.contains(pane))
            #expect(words.contains(stored))
            #expect(!words.contains(running))
            try await banners.interact(.notice(.retry)) {
                try banners.click("Retry")
            }
            #expect(asked.ways == ["retry"])
        }
        try await hosting(importStatus: run) { banners, _ in
            try await banners.settle()
            #expect(try banners.words().contains(running))
            #expect(try !offers("Retry", in: banners))
        }
    }

    @Test("Retry is off while the person cannot edit")
    func retryIsOffWhileThePersonCannotEdit() async throws {
        try await hosting(failure: Self.offline, canEdit: false) {
            banners,
            asked in
            try await banners.settle()
            #expect(try !banners.element("Retry").enabled)
            try await banners.interact(.notice(.pressOffButton)) {
                try banners.click("Retry")
            }
            #expect(asked.ways.isEmpty)
        }
    }

    /// One album in the library gives View in library, which views it.
    private func oneAlbumViewsIt(
        _ status: BridgeLibraryStatus,
        saying title: String
    ) async throws {
        try await hosting(libraryStatus: status) { banners, asked in
            try await banners.settle()
            #expect(try banners.words().contains(title))
            try await banners.interact(.notice(.pressButton)) {
                try banners.click("View in library")
            }
            #expect(asked.ways == ["first"])
        }
    }

    /// Several albums give a menu of their titles, which views the one
    /// picked.
    private func severalAlbumsOpenAMenu(
        _ status: BridgeLibraryStatus,
        saying title: String
    ) async throws {
        try await hosting(libraryStatus: status) { banners, asked in
            try await banners.settle()
            #expect(try banners.words().contains(title))
            try await banners.interact(.notice(.openChoices)) {
                try banners.click("View in library")
                try await banners.settle("the menu to open") {
                    OpenMenu.line(Self.second.albumTitle) != nil
                }
            }
            #expect(
                OpenMenu.titles()
                    == [Self.first.albumTitle, Self.second.albumTitle]
            )
            #expect(asked.ways.isEmpty)
            try await banners.interact(.notice(.pickChoice)) {
                try OpenMenu.press(Self.second.albumTitle)
            }
            #expect(asked.ways == ["second"])
        }
    }

    /// Hosts the banners, which show none by default, and runs `body` with
    /// what their presses ask for.
    private func hosting(
        libraryStatus: BridgeLibraryStatus? = nil,
        importStatus: BridgeCandidateImportStatus? = nil,
        error: DisplayError? = nil,
        failure: BridgeError? = nil,
        canEdit: Bool = true,
        _ body: (HostedComponent, Asked) async throws -> Void
    ) async throws {
        let asked = Asked()
        try await HostedComponent.hosting(
            VStack(spacing: ThemeSpace.related) {
                ImportConfirmationBanners(
                    libraryStatus: libraryStatus,
                    importStatus: importStatus,
                    error: error,
                    failure: failure,
                    canEdit: .value(canEdit),
                    onRetry: { asked.ways.append("retry") },
                    onViewInLibrary: { asked.ways.append($0) }
                )
            }
            .frame(width: 600),
            size: NSSize(width: 600, height: 300)
        ) { banners in
            try await body(banners, asked)
        }
    }

    private func offers(_ name: String, in banners: HostedComponent) throws
        -> Bool
    {
        try banners.elements().contains { $0.names.contains(name) }
    }
}
