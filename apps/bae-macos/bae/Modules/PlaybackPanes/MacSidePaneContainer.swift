import BaeKitViews
import MacServices
import Playlists
import SwiftUI

/// The side pane over the stores: the panel's tabs and Close, and the tab's
/// own start of the top and content.
public struct MacSidePaneContainer: View {
    @CountsBody(MacSidePaneContainer.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore

    let onClose: () -> Void
    let onInsertTracks: ([String], Int) -> Void

    public init(
        onClose: @escaping () -> Void,
        onInsertTracks: @escaping ([String], Int) -> Void
    ) {
        self.onClose = onClose
        self.onInsertTracks = onInsertTracks
    }

    public var body: some View {
        MacSidePane(
            tab: uiStore.sidePaneTab,
            onSelectTab: { uiStore.selectSidePaneTab($0) },
            lead: {
                if uiStore.sidePaneTab == .playlists {
                    PlaylistsPaneLeadContainer()
                }
            },
            onClose: onClose,
            content: {
                switch uiStore.sidePaneTab {
                case .queue:
                    MacPlaybackQueueContainer(
                        onInsertTracks: onInsertTracks
                    )
                case .playlists:
                    MacPlaylistsList()
                case .history:
                    MacHistoryPage()
                }
            }
        )
        .countsLayout(countsBody)
    }
}
