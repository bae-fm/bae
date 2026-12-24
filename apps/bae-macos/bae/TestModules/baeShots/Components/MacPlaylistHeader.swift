import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import SwiftUI

@testable import MacServices
@testable import Playlists
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacPlaylistHeader`: the person's own playlist shared with everyone
    /// and private, another person's, and the options menu open.
    public static let macPlaylistHeaderScenes: [ShotScene] = [
        playlistHeader(
            "mac.component.playlist-header.only-me",
            summary: playlistSummary(
                owner: "Ana",
                sharing: .private,
                yours: true
            )
        ),
        playlistHeader(
            "mac.component.playlist-header.everyone",
            summary: playlistSummary(
                owner: "Ana",
                sharing: .household,
                yours: true
            )
        ),
        playlistHeader(
            "mac.component.playlist-header.no-options",
            summary: playlistSummary(
                owner: "Ana",
                sharing: .household,
                yours: false
            )
        ),
        playlistHeader(
            "mac.component.playlist-header.options-open",
            summary: playlistSummary(
                owner: "Ana",
                sharing: .private,
                yours: true
            ),
            height: 230,
            optionsOpen: true
        ),
    ]

    private static func playlistHeader(
        _ id: String,
        summary: BridgePlaylistSummary,
        height: CGFloat = 110,
        optionsOpen: Bool = false
    ) -> ShotScene {
        component(id, width: 404, height: height, images: coverStore()) {
            MacPlaylistHeader(
                summary: summary,
                deleting: .constant(nil)
            )
            .environment(Playback.stub())
            .environment(UiStore())
            .frame(width: 404, alignment: .leading)
            .overlay(alignment: .topLeading) {
                if optionsOpen {
                    // Under the ⋯, which follows Play: the menu's right
                    // edge is the button's, 204.5 points in, and its top
                    // 4 points under the button's bottom.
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
                    .padding(.leading, 204.5 - 141 + 0.5)
                    .padding(.top, 106)
                }
            }
        }
    }
}
