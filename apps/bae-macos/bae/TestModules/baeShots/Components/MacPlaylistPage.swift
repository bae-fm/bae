import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import AlbumTracks
@testable import Fixtures
@testable import MacServices
@testable import Playlists
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacPlaylistPage` for the person's own playlist shared with everyone
    /// and kept private, with its menu open, and for one another person
    /// shared.
    public static let macPlaylistPageScenes: [ShotScene] = [
        playlistPage(
            "mac.component.playlist-page.only-me",
            summary: playlistSummary(
                owner: "Ana",
                sharing: .private,
                yours: true
            )
        ),
        playlistPage(
            "mac.component.playlist-page.everyone",
            summary: playlistSummary(
                owner: "Ana",
                sharing: .household,
                yours: true
            )
        ),
        playlistPage(
            "mac.component.playlist-page.no-options",
            summary: playlistSummary(
                owner: "Ana",
                sharing: .household,
                yours: false
            )
        ),
        playlistPage(
            "mac.component.playlist-page.options-open",
            summary: playlistSummary(
                owner: "Ana",
                sharing: .private,
                yours: true
            ),
            optionsOpen: true
        ),
    ]

    /// The header's bottom, 115 points down, and the section gap.
    private static let tracksSlotTop: CGFloat = 115 + ThemeSpace.section

    private static func playlistPage(
        _ id: String,
        summary: BridgePlaylistSummary,
        optionsOpen: Bool = false
    ) -> ShotScene {
        // The stores the capture waits on are the ones the page draws from.
        let images = coverStore()
        let playlistId = summary.card.id
        let backing = boardLibraryBacking(
            uiStore: UiStore(),
            playlistHeads: [
                playlistId: BridgePlaylistHead(summary: summary, empty: true)
            ]
        )
        let projections = LibraryProjectionStore(library: backing.library)
        return component(
            id,
            width: 842,
            height: 240,
            images: images,
            isReady: { projections.playlistHead.delivered },
            view: {
                // The scene draws a slot for the tracks, so only the head's read
                // has a value, and nothing closes on a missing playlist.
                projections.activatePlaylist(playlistId) { _ in }
                return MacPlaylistPage(playlistId: playlistId)
                    // Inside the preview environment, whose empty image store and
                    // library projections would otherwise be the nearest the page
                    // reads.
                    .environment(images)
                    .environment(projections)
                    .albumDetailPreviewEnvironment()
                    .environment(backing.session)
                    .frame(width: 842, alignment: .leading)
                    .overlay(alignment: .topLeading) {
                        // Where the preview draws its slot for the tracks, under the
                        // header and its section gap, in the page's side margins.
                        PreviewSlot("Tracks")
                            .padding(.top, tracksSlotTop)
                            .padding(
                                .horizontal,
                                MacTrackRow.hang(
                                    leadWidth: MacPlaylistPage.numberWidth
                                )
                            )
                    }
                    .overlay(alignment: .topLeading) {
                        if optionsOpen {
                            // Under the ⋯, which follows Play: the menu's right edge
                            // is the button's, 234.5 points in, and its top 4 points
                            // under the button's bottom.
                            MacMenuInPlace(
                                {
                                    MacPlaylistsMenu(
                                        onShuffle: {},
                                        owner: MacPlaylistsMenu.OwnerActions(
                                            edit: {},
                                            delete: {}
                                        )
                                    )
                                },
                                highlighted: 0
                            )
                            .padding(.leading, 234.5 - 141 + 0.5)
                            .padding(.top, 118)
                        }
                    }
            }
        )
    }
}
