import BaeKit
import SwiftUI

/// A work's detail: its child works, the releases that carry it, and its
/// recordings. Child works and releases open on tap; a recording opens its
/// album at the track and offers the track menu.
struct MacWorkDetail: View {
    let detail: BridgeWorkDetail
    let openWork: (String) -> Void
    let openAlbum: (String, String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.group) {
            Text(detail.work.title)
                .themeText(.title)
                .lineLimit(2)
            if detail.childWorkCount > 0 {
                MacSectionHeader(title: String(localized: "Works"))
                VStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                    ForEach(detail.childWorks, id: \.workId) { work in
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
            if detail.releaseCount > 0 {
                MacSectionHeader(title: String(localized: "Releases"))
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
            if detail.trackCount > 0 {
                MacSectionHeader(title: String(localized: "Recordings"))
                VStack(alignment: .leading, spacing: ThemeSpace.hairline) {
                    ForEach(detail.tracks, id: \.trackId) { track in
                        MacLibraryRow(
                            title: track.display.title,
                            subtitle: track.display.albumTitle,
                            credit: true
                        )
                        .listedTrackMenu(track)
                        .opensAlbumOnDoubleClick(track)
                    }
                }
            }
        }
    }

    private func workReleaseMetadata(
        _ release: BridgeWorkReleaseSummary
    ) -> String {
        release.metadataText
    }
}
