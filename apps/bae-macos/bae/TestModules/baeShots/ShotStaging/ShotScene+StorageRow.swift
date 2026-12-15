import BaeKit
import Foundation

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
    /// album `albumId`, with `upload` where its files are being sent and
    /// `picture` as the release's cover.
    static func storageRow(
        _ row: BoardRow,
        releaseId: String,
        albumId: String,
        upload: BridgeReleaseUpload? = nil,
        picture: BridgeImageRef? = nil
    ) -> BridgeStorageRow {
        let transitioning =
            upload != nil || row.status == .uploading
            || row.status == .pinning(step: .running)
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
                media: row.media,
                mediaTerms: bridgeMediaTerms(media: row.media),
                storageActions: [],
                upload: upload,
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
