import BaeKit
import Foundation

@testable import MacServices
@testable import ShotsHarness

extension ShotScene {
    /// One of the board's Storage Manager rows.
    struct BoardRow {
        let title: String
        let artist: String
        let media: [BridgeMediaCount]
        let status: BridgeStorageRowStatus
        let files: Int64
        let megabytes: UInt64
        let added: String
    }

    /// A row of the Storage Manager's table: `row` as release `releaseId` of
    /// album `albumId`, with `picture` as the release's cover.
    static func storageRow(
        _ row: BoardRow,
        releaseId: String,
        albumId: String,
        picture: BridgeImageRef? = nil
    ) -> BridgeStorageRow {
        let transitioning =
            switch row.status {
            case .uploading, .pinning(.running): true
            default: false
            }
        guard
            let added = ISO8601DateFormatter()
                .date(from: "\(row.added)T12:00:00Z")
        else {
            preconditionFailure("the row's date is written as YYYY-MM-DD")
        }
        return BridgeStorageRow(
            release: BridgeReleaseSummary(
                id: releaseId,
                albumId: albumId,
                mediaTerms: PreviewData.releaseMediaTerms(row.media),
                storageActions: [],
                fileCount: row.files,
                totalSize: row.megabytes * 1_000_000,
                cover: picture
            ),
            album: BridgeAlbum(
                id: albumId,
                title: row.title,
                year: nil,
                isCompilation: false,
                artistLine: .named(row.artist),
                primaryReleaseId: releaseId,
                cover: nil
            ),
            status: row.status,
            cancelOnly: transitioning,
            dateAdded: added
        )
    }
}
