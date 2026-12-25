import BaeKit
import BaeKitViews
import LibraryKit
import MacServices
import SwiftUI

/// The controls of the library's heading for the view the Library shows. The
/// heading installs them once and keeps them as the person moves between the
/// views, so they read which view shows in their own body.
struct MacLibraryHeadingControls: View {
    @CountsBody(MacLibraryHeadingControls.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryBrowseSession.self)
    private var session

    var body: some View {
        HStack(spacing: ThemeSpace.related) {
            switch uiStore.libraryBrowserMode {
            case .albums:
                MacCheckbox(
                    "Group by artist",
                    isOn: Binding(
                        get: { session.albumGrouping.byArtist },
                        set: { session.setGroupAlbumsByArtist($0) }
                    )
                )
                MacSortCriteriaContainer(slot: session.albums)
            case .composers:
                MacSortCriteriaContainer(slot: session.composers)
            case .artists:
                MacSortCriteriaContainer(slot: session.artists)
            }
        }
        .countsLayout(countsBody)
    }
}
