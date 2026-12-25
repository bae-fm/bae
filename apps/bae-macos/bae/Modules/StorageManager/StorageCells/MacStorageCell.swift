import BaeKit
import BaeKitStore
import BaeKitViews
import SwiftUI

/// One cell of a release's row in the Storage Manager's table, for its
/// column: the cover and title, the artist, the media, the storage, or one of
/// the numbers. The table's cell (`HostingTableCell`) holds the side padding,
/// as the board's table cell does. Needs `DownloadStore`, `OutboxStore` and `ImageStore` in the
/// environment.
struct MacStorageCell: View {
    @CountsBody(MacStorageCell.self)
    private var countsBody

    let release: ReleaseSummary
    let album: BridgeAlbum
    let status: BridgeStorageRowStatus
    let dateAdded: Date
    let column: StorageTableColumn

    @Environment(BugReports.self)
    private var bugReports

    var body: some View {
        Group {
            switch column {
            case .release:
                MacReleaseCell(release: release, album: album)
            case .artist:
                Text(album.artistLine.text).lineLimit(1)
            case .media:
                Text(
                    release.media.isEmpty
                        ? "\u{2014}"
                        : release.mediaText(reportingTo: bugReports)
                )
            case .storage:
                MacStorageChip(
                    releaseId: release.id,
                    status: status
                )
            case .files:
                Text(verbatim: release.fileCount.formatted())
                    .monospacedDigit()
                    .frame(maxWidth: .infinity, alignment: .trailing)
            case .size:
                Text(release.totalSizeText)
                    .monospacedDigit()
                    .frame(maxWidth: .infinity, alignment: .trailing)
            case .dateAdded:
                Text(dateAdded, format: .dateTime.year().month().day())
                    .monospacedDigit()
                    .lineLimit(1)
            }
        }
        .frame(maxWidth: .infinity, alignment: cellAlignment(column))
        .countsLayout(countsBody)
    }
}
