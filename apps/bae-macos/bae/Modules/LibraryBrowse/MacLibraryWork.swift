import BaeKit
import BaeKitServices
import BaeKitViews
import MacServices
import PageHeading
import SwiftUI

/// A work's page as the Library shows it opened in place: the work's read
/// while it shows, its detail once the read arrives, or why it failed.
public struct MacLibraryWork: View {
    @CountsBody(MacLibraryWork.self)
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
        .overlay { failure }
        // A page with nothing to show says why in its own place; a failure
        // over the page it shows takes the alert.
        .onChange(of: libraryProjections.work.error?.line) { _, line in
            if let line, libraryProjections.work.value != nil {
                uiStore.showError(line)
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

    /// Why the read failed, over the whole page, while there is no work to
    /// show.
    @ViewBuilder
    private var failure: some View {
        if libraryProjections.work.value == nil,
            let error = libraryProjections.work.error
        {
            MacNotice(
                title: String(localized: "Could not load this work"),
                advice: nil,
                error: error,
                look: .centered,
                action: error.retryAction {
                    libraryProjections.retryWork()
                }
            )
        }
    }
}
