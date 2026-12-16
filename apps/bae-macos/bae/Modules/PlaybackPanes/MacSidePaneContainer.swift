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

    let initialHoveredEntry: String?
    let onClose: () -> Void
    let onInsertTracks: ([String], Int) -> Void

    public init(
        initialHoveredEntry: String?,
        onClose: @escaping () -> Void,
        onInsertTracks: @escaping ([String], Int) -> Void
    ) {
        self.initialHoveredEntry = initialHoveredEntry
        self.onClose = onClose
        self.onInsertTracks = onInsertTracks
    }

    public var body: some View {
        MacQueuePanel(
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
                    QueueTabContainer(
                        initialHoveredEntry: initialHoveredEntry,
                        onInsertTracks: onInsertTracks
                    )
                case .playlists:
                    PlaylistsContent()
                case .history:
                    Color.clear.modifier(ShowsHistory())
                }
            }
        )
        .countsLayout(countsBody)
    }
}
