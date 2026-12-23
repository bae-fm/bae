import BaeKit
import Foundation

@testable import MacServices
@testable import ShotsHarness

extension ShotScene {
    static let boardRows: [BoardRow] = [
        BoardRow(
            title: "Blue Room Sessions",
            artist: "Ines Varga Trio",
            media: PreviewData.media(.cd),
            status: .inStorage,
            files: 12,
            megabytes: 412,
            added: "2026-10-02"
        ),
        BoardRow(
            title: "Copper Sky",
            artist: "Odile Fen",
            media: PreviewData.media(.cd),
            status: .onOneDevice,
            files: 11,
            megabytes: 388,
            added: "2026-10-04"
        ),
        BoardRow(
            title: "Driftwood",
            artist: "Mara Quill",
            media: PreviewData.media(.vinyl),
            status: .pinned,
            files: 8,
            megabytes: 301,
            added: "2026-09-21"
        ),
        BoardRow(
            title: "Field Recordings",
            artist: "Mara Quill",
            media: PreviewData.media(.cd, 2),
            status: .uploading(step: .sending),
            files: 24,
            megabytes: 902,
            added: "2026-11-06"
        ),
        BoardRow(
            title: "Glass Harbor",
            artist: "Ines Varga Trio",
            media: PreviewData.media(.cd),
            status: .inStorage,
            files: 9,
            megabytes: 356,
            added: "2026-08-30"
        ),
        BoardRow(
            title: "Late Arrivals",
            artist: "The Cold Assassins",
            media: PreviewData.media(.cd),
            status: .pinning(step: .running),
            files: 10,
            megabytes: 344,
            added: "2026-10-12"
        ),
        BoardRow(
            title: "Low Tide Hours",
            artist: "Mara Quill",
            media: PreviewData.media(.cd),
            status: .inStorage,
            files: 10,
            megabytes: 402,
            added: "2026-07-14"
        ),
        BoardRow(
            title: "Northbound",
            artist: "Mara Quill",
            media: PreviewData.media(.cd),
            status: .onOneDevice,
            files: 12,
            megabytes: 415,
            added: "2026-11-01"
        ),
        BoardRow(
            title: "Paper Lanterns",
            artist: "The Cold Assassins",
            media: PreviewData.media(.vinyl),
            status: .inStorage,
            files: 9,
            megabytes: 288,
            added: "2026-06-03"
        ),
        BoardRow(
            title: "Long Weekend",
            artist: "The Cold Assassins",
            media: PreviewData.media(.cd),
            status: .inStorage,
            files: 11,
            megabytes: 377,
            added: "2026-05-19"
        ),
        BoardRow(
            title: "Small Hours",
            artist: "Tomas Brell",
            media: PreviewData.media(.cd),
            status: .inStorage,
            files: 8,
            megabytes: 265,
            added: "2026-04-28"
        ),
        BoardRow(
            title: "Winter Kitchen",
            artist: "Odile Fen",
            media: PreviewData.media(.cd),
            status: .pinned,
            files: 10,
            megabytes: 331,
            added: "2026-03-02"
        ),
    ]

    /// The twelve releases the board's Storage Manager lists, release `n` as
    /// `rel-row-n` in the order the board lists them.
    static let boardStorageRows: [BridgeStorageRow] = boardRows.enumerated()
        .map { offset, row in
            storageRow(
                row,
                releaseId: "rel-row-\(offset + 1)",
                albumId: "album-row-\(offset + 1)",
                upload: row.status == .uploading(step: .sending)
                    ? shotUpload(queued: 0, uploading: 1, step: .sending)
                    : nil,
                picture: BridgeImageRef(
                    id: row.title,
                    version: "1",
                    imageType: .cover
                )
            )
        }

    /// The twelve releases with each of `releaseIds` pinned, for a board
    /// that draws one of them pinned where the others draw it in the cloud.
    static func boardStorageRows(
        drawingPinned releaseIds: Set<String>
    ) -> [BridgeStorageRow] {
        boardStorageRows.map { row in
            var row = row
            if releaseIds.contains(row.id) {
                row.status = .pinned
            }
            return row
        }
    }
}
