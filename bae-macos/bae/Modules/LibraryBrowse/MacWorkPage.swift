import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import PageHeading
import SwiftUI

/// A work's page as the Library shows it opened in place: the work's read
/// while it shows, and its detail once the read arrives.
public struct MacWorkPage: View {
    @CountsBody(MacWorkPage.self)
    private var countsBody

    let workId: String

    public init(
        workId: String
    ) {
        self.workId = workId
    }

    @Environment(LibraryProjectionStore.self)
    private var libraryProjections
    @Environment(UiStore.self)
    private var uiStore

    public var body: some View {
        ScrollView {
            if let workDetail = libraryProjections.work.value {
                MacWorkDetail(
                    detail: workDetail,
                    openWork: { uiStore.openWork($0) },
                    openAlbum: { albumId, releaseId in
                        uiStore.navigateToAlbum(albumId, releaseId: releaseId)
                    }
                )
                .frame(maxWidth: .infinity, alignment: .leading)
                .collapsesLibraryHeading()
            }
        }
        .clearsPicksWhenShown()
        .detailRead(
            id: workId,
            activate: libraryProjections.activateWork,
            deactivate: libraryProjections.deactivateWork
        )

        .countsLayout(countsBody)
    }
}
