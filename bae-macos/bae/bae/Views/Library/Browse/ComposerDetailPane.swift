import BaeKit
import SwiftUI

/// The composer mode's detail pane: a composer's person page, or a work's
/// detail.
struct ComposerDetailPane: View {
    /// The selected work's detail, once it has been read.
    let workDetail: BridgeWorkDetail?
    @Environment(LibraryBrowseSession.self)
    private var session
    @Environment(UiStore.self)
    private var uiStore

    var body: some View {
        switch session.detailSelection {
        case .none:
            // Nothing chosen: the placeholder fills the pane, centred.
            PlaceholderTitle("Composers")
        case .composer(let artistId):
            MacPersonPage(artistId: artistId)
        case .work:
            work
        }
    }

    private var work: some View {
        ScrollView {
            if let workDetail {
                MacWorkDetail(
                    detail: workDetail,
                    openWork: { session.selectWork($0) },
                    openAlbum: { albumId, releaseId in
                        uiStore.navigateToAlbum(albumId, releaseId: releaseId)
                    }
                )
                .frame(maxWidth: 900, alignment: .leading)
                .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .reportsHeaderScroll()
        .clearsPicksWhenShown()
    }
}
