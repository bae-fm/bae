import BaeKit
import BaeKitServices
import BaeKitViews
import MacComponents
import MacServices
import SwiftUI

/// What starts the side pane's top on the Playlists tab: the + that makes a
/// playlist over the list, or the back button to the list while a playlist is
/// open.
public struct PlaylistsPaneLead: View {
    @CountsBody(PlaylistsPaneLead.self)
    private var countsBody

    /// What the tab shows under it.
    public enum Shown {
        case list(canCreate: Bool, onNew: () -> Void)
        case playlist(onBack: () -> Void)
    }

    let shown: Shown

    public init(shown: Shown) {
        self.shown = shown
    }

    public var body: some View {
        Group {
            switch shown {
            case .list(let canCreate, let onNew):
                MacIconButton(
                    symbol: "plus",
                    label: "New playlist…",
                    action: onNew
                )
                .disabled(!canCreate)
            case .playlist(let onBack):
                MacBackButton(
                    backTitle: String(localized: "Playlists"),
                    onBack: onBack
                )
            }
        }
        .countsLayout(countsBody)
    }
}

/// Reads the stores for `PlaylistsPaneLead`. The + is off until core says the
/// person can make a playlist, which one with no profile cannot.
public struct PlaylistsPaneLeadContainer: View {
    @CountsBody(PlaylistsPaneLeadContainer.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryProjectionStore.self)
    private var libraryProjections

    public init() {}

    public var body: some View {
        PlaylistsPaneLead(shown: shown)
            .countsLayout(countsBody)
    }

    private var shown: PlaylistsPaneLead.Shown {
        if uiStore.openPlaylistId != nil {
            return .playlist { uiStore.closePlaylist() }
        }
        return .list(
            canCreate: libraryProjections.canCreatePlaylist.value == true
        ) {
            uiStore.presentNewPlaylist(
                NewPlaylistSheetState(
                    picked: DraggedTracks(list: .release, trackIds: [])
                )
            )
        }
    }
}
