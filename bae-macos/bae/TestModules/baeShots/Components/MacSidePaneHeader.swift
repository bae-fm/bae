import BaeKit
import SwiftUI

@testable import MacServices
@testable import PlaybackPanes
@testable import Playlists
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacSidePaneHeader`, one shot for each row of its preview.
    public static let macSidePaneHeaderScenes: [ShotScene] = [
        sidePaneHeader("mac.component.side-pane-header.queue", .queue),
        sidePaneHeader(
            "mac.component.side-pane-header.playlists",
            .playlists,
            lead: .list(canCreate: true) {}
        ),
        sidePaneHeader(
            "mac.component.side-pane-header.playlist-open",
            .playlists,
            lead: .playlist {}
        ),
        sidePaneHeader("mac.component.side-pane-header.history", .history),
    ]

    private static func sidePaneHeader(
        _ id: String,
        _ tab: SidePaneTab,
        lead: PlaylistsPaneLead.Shown? = nil
    ) -> ShotScene {
        component(id, height: 50) {
            MacSidePaneHeader(
                tab: tab,
                onSelectTab: { _ in },
                lead: {
                    if let lead { PlaylistsPaneLead(shown: lead) }
                },
                onClose: {}
            )
        }
    }
}
