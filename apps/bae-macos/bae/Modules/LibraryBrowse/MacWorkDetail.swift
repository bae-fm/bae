import BaeKit
import BaeKitServices
import BaeKitViews
import LibraryKit
import SwiftUI

/// A work's detail: its child works, the releases that carry it, and its
/// recordings. Child works and releases open on tap; a recording is a track
/// row, which opens its album at the track on a double-click.
struct MacWorkDetail: View {
    @CountsBody(MacWorkDetail.self)
    private var countsBody

    let detail: WorkPageValue
    let openWork: (String) -> Void
    let openAlbum: (String, String) -> Void

    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            Text(detail.work.title)
                .themeText(.title)
                .lineLimit(2)
            if detail.sections.childWorkCount > 0 {
                MacListHeading(title: String(localized: "Works"))
                VStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                    ForEach(detail.parts, id: \.workId) { work in
                        MacLibraryRowButton(
                            picture: work.representativeCover,
                            title: work.title,
                            subtitle: work.composerNames,
                            bleed: true,
                            action: { openWork(work.workId) }
                        )
                    }
                }
            }
            if detail.sections.releaseCount > 0 {
                MacListHeading(title: String(localized: "Releases"))
                VStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                    ForEach(detail.releases, id: \.releaseId) { release in
                        MacLibraryRowButton(
                            picture: release.cover,
                            title: release.albumTitle,
                            subtitle: workReleaseMetadata(release),
                            bleed: true,
                            action: {
                                openAlbum(release.albumId, release.releaseId)
                            }
                        )
                    }
                }
            }
            if detail.sections.trackCount > 0 {
                MacListHeading(title: String(localized: "Recordings"))
                // The board stacks the recordings with no gap between them,
                // where the releases above keep a hairline.
                VStack(alignment: .leading, spacing: 0) {
                    ForEach(detail.tracks) { row in
                        PageTrackRow(
                            track: row.track,
                            current: row.current,
                            list: .work(workId: detail.work.workId)
                        )
                    }
                }
            }
        }
        .clearsPicksWhenShown()
        .countsLayout(countsBody)
    }

    private func workReleaseMetadata(
        _ release: BridgeWorkReleaseSummary
    ) -> String {
        release.metadataText(reportingTo: bugReports)
    }
}
