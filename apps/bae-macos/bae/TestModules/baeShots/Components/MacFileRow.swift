import BaeKit
import BaeKitStore
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager

extension ShotScene {
    /// `MacFileRow`, a file of the inspector at rest, waiting, moving,
    /// selected, the file a move stopped on because its original changed,
    /// the file an upload waits for because its original is missing, and, on
    /// the Mac that keeps the library, an original missing and one changed.
    public static let macFileRowScenes: [ShotScene] = [
        fileRow(
            "mac.component.file-row.at-rest",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000
            )
        ),
        fileRow(
            "mac.component.file-row.queued",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                upload: BridgeFileUpload(
                    fileId: "01 Harbor Lights.flac",
                    state: .waiting,
                    pending: nil
                )
            )
        ),
        fileRow(
            "mac.component.file-row.queued-to-pin",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                download: .waiting(kind: .pin)
            )
        ),
        fileRow(
            "mac.component.file-row.queued-to-move",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                download: .waiting(kind: .moveToThisDevice)
            )
        ),
        fileRow(
            "mac.component.file-row.sending",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                upload: BridgeFileUpload(
                    fileId: "01 Harbor Lights.flac",
                    state: .uploading,
                    pending: nil
                )
            )
        ),
        fileRow(
            "mac.component.file-row.pinning",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                download: .downloading(
                    kind: .pin,
                    fileId: "01 Harbor Lights.flac"
                )
            )
        ),
        fileRow(
            "mac.component.file-row.moving",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                download: .downloading(
                    kind: .moveToThisDevice,
                    fileId: "moved-file"
                )
            )
        ),
        fileRow(
            "mac.component.file-row.error",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                problem: .originalChanged
            )
        ),
        fileRow(
            "mac.component.file-row.waiting",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                problem: .originalMissing
            )
        ),
        fileRow(
            "mac.component.file-row.original-missing",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                problem: .unavailable(problem: .missing)
            )
        ),
        fileRow(
            "mac.component.file-row.original-changed",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000,
                problem: .unavailable(problem: .changed)
            )
        ),
        fileRow(
            "mac.component.file-row.selected",
            inspectorFile(
                "01 Harbor Lights.flac",
                size: 34_100_000
            ),
            selected: true
        ),
        fileRow(
            "mac.component.file-row.long-name",
            inspectorFile(
                "01 Harbor Lights (Recorded Live at the Harbor Hall, Second Night).flac",
                size: 98_400_000
            )
        ),
    ]

    private static func inspectorFile(
        _ name: String,
        size: UInt64,
        upload: BridgeFileUpload? = nil,
        download: BridgeFileDownload? = nil,
        problem: BridgeFileProblem? = nil
    ) -> BridgeStorageInspectorFile {
        BridgeStorageInspectorFile(
            id: name,
            originalFilename: name,
            fileSize: size,
            upload: upload,
            download: download,
            problem: problem
        )
    }

    private static func fileRow(
        _ id: String,
        _ row: BridgeStorageInspectorFile,
        selected: Bool = false
    ) -> ShotScene {
        component(id, height: 50) {
            // The inspector's list makes each row a button, as it does in
            // the app; the list is one row tall.
            AccentSelectionList(
                rows: [row],
                id: \.id,
                selection: Binding<String?>
                    .constant(
                        selected ? row.id : nil
                    )
            ) { row in
                MacFileRow(row: row)
            }
            .frame(height: 32)
            .environment(
                OutboxStore(
                    uploadsPaused: false,
                    fileShares: .fileShares(
                        holding: ["01 Harbor Lights.flac": 0.7]
                    )
                )
            )
            .environment(
                DownloadStore(
                    fileShares: .fileShares(
                        holding: ["01 Harbor Lights.flac": 0.4]
                    ),
                    moveFileShares: .fileShares(holding: ["moved-file": 0.4])
                )
            )
        }
    }
}
