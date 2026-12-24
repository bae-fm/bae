import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import Testing

@testable import AlbumTracks
@testable import LibraryKit

@Suite("Add to playlist menu")
struct MacPlaylistsAddToPlaylistTests {
    private func summary(_ name: String) -> BridgePlaylistCard {
        BridgePlaylistCard(
            id: "id-\(name)",
            name: name,
            sharing: .private,
            trackCount: BridgeCountLabel(
                key: "core.library.track_count",
                count: 1
            ),
            cover: .single(cover: nil)
        )
    }

    private func titles(_ entries: [MacMenuEntry]) -> [String] {
        entries.map {
            switch $0 {
            case .item(let item): item.title
            case .submenu(let title, _, _): title
            case .divider: "-"
            case .header(let title): title
            case .note(let words): words
            }
        }
    }

    /// What the menu offers for reads that stand so.
    private func offer(
        targets: LibraryProjectionState<[BridgePlaylistCard]> = .init(
            value: [],
            delivered: true
        ),
        targetsEmpty: LibraryProjectionState<Bool> = .init(
            value: true,
            delivered: true
        ),
        canCreate: LibraryProjectionState<Bool> = .init(
            value: true,
            delivered: true
        )
    ) -> TrackPlaylistChoices.Offer {
        TrackPlaylistChoices.Offer(
            targets: targets,
            targetsEmpty: targetsEmpty,
            canCreate: canCreate
        )
    }

    private func entries(
        _ offer: TrackPlaylistChoices.Offer
    ) -> [MacMenuEntry] {
        MacPlaylistsAddToPlaylist(
            offer: offer,
            onAdd: { _ in },
            onNewPlaylist: {}
        )
        .entries
    }

    @Test(
        "it offers nothing until the playlists are read, or without a profile"
    )
    func offersNothingWithoutPlaylistsOrAProfile() {
        #expect(entries(offer(targets: .init())).isEmpty)
        let failed = DisplayError(line: "database is locked")
        let noProfile = offer(
            targets: .init(error: failed),
            canCreate: .init(value: false, delivered: true)
        )
        #expect(entries(noProfile).isEmpty)
    }

    @Test("after a first read fails, the submenu says so")
    func saysThatAFirstReadFailed() {
        let failed = DisplayError(line: "database is locked")
        let offers = [
            offer(targets: .init(error: failed)),
            offer(targetsEmpty: .init(error: failed)),
            offer(canCreate: .init(error: failed)),
        ]
        for unread in offers {
            guard case .submenu(_, let items, _) = entries(unread).first else {
                Issue.record("the first entry is the submenu")
                continue
            }
            #expect(titles(items) == ["Could not read your library"])
        }
        let kept = offer(
            targets: .init(value: [], delivered: true, error: failed)
        )
        #expect(kept == .offered([], targetsEmpty: true))
    }

    @Test("it lists the person's playlists, then New playlist…")
    func listsThePlaylistsThenNew() {
        var added: [String] = []
        var started = 0
        let menu = MacPlaylistsAddToPlaylist(
            offer: .offered(
                [summary("Late night"), summary("Running")],
                targetsEmpty: false
            ),
            onAdd: { added.append($0) },
            onNewPlaylist: { started += 1 }
        )

        guard case .submenu(_, let items, _) = menu.entries[0] else {
            Issue.record("the first entry is the submenu")
            return
        }
        #expect(
            titles(items) == ["Late night", "Running", "-", "New playlist…"]
        )
        if case .item(let item) = items[1] { item.action() }
        if case .item(let item) = items[3] { item.action() }
        #expect(added == ["id-Running"])
        #expect(started == 1)
        // The menus the boards draw end the track's menu on Save as… and the
        // picked tracks' menu on this submenu, with no rule after it.
        #expect(menu.entries.count == 1)
    }

    @Test("with no playlist of the person's, it offers New playlist… alone")
    func offersNewAlone() {
        let menu = MacPlaylistsAddToPlaylist(
            offer: .offered([], targetsEmpty: true),
            onAdd: { _ in },
            onNewPlaylist: {}
        )
        guard case .submenu(_, let items, _) = menu.entries[0] else {
            Issue.record("the first entry is the submenu")
            return
        }
        #expect(titles(items) == ["New playlist…"])
    }
}
