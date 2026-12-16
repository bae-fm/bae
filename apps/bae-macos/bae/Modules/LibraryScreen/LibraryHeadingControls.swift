import BaeKitViews
import LibraryKit
import MacServices
import SwiftUI

/// The controls at the end of the library's heading: the shown view's
/// sorting and the albums' grouping.
struct LibraryHeadingControls: View {
    @CountsBody(LibraryHeadingControls.self)
    private var countsBody

    @Environment(UiStore.self)
    private var uiStore
    @Environment(LibraryBrowseSession.self)
    private var session

    var body: some View {
        Group {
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
