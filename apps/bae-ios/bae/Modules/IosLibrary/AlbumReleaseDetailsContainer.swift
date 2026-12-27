import BaeKit
import BaeKitServices
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The details of the release `releaseId` names, read live, as the album page
/// draws them under its last track. The block is a blank row while the read
/// answers, and a read that fails says so in a notice with Retry and Details.
struct AlbumReleaseDetailsContainer: View, Equatable {
    @CountsBody(AlbumReleaseDetailsContainer.self)
    private var countsBody

    let releaseId: String

    @Environment(AlbumDetailsReads.self)
    private var reads
    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports

    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.releaseId == rhs.releaseId
    }

    var body: some View {
        DetailReadContainer(id: releaseId, open: reads.releaseDetails) { state, retry in
            switch state {
            case .reading:
                // The page's lazy stack draws a change of a block only while
                // the block is on screen. At the page's end a block with no
                // height is never on screen, and its details never show.
                Color.clear.frame(height: ThemeSize.hitTarget)
            case .missing:
                EmptyView()
            case .failed(let error):
                IosNotice(
                    Text("Could not load the details"),
                    tone: .danger,
                    primary: IosNoticeButton(label: Text("Retry"), action: retry),
                    secondary: IosNoticeButton(label: Text("Details")) {
                        messages.show(error)
                    }
                )
                .padding(.top, ThemeSpace.section)
                .padding(.horizontal, ThemeSpace.edge)
            case .read(let details):
                IosReleaseDetails(
                    lines: details.lines(reportingTo: bugReports),
                    sections: details.creditsPage,
                    links: details.links,
                    discogsPage: details.head.discogsPage
                )
            }
        }
        .countsLayout(countsBody)
    }
}
