import BaeKit
import BaeKitViews
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageManager

extension ShotScene {
    /// `MacItem`, one shot for each row of its preview.
    public static var macItemScenes: [ShotScene] {
        [
            // `MacItem` among a list's rows, with a failed transfer's notice between
            // two files.
            component(
                "mac.component.item.among-rows-with-a-notice",
                height: 210
            ) {
                let op = BridgeDownloadOp(
                    releaseId: "rel-glass-harbor",
                    kind: .pin,
                    fileCount: 9,
                    totalSize: 356_000_000,
                    release: BridgeQueuedRelease(title: "Glass Harbor"),
                    createdAt: 0,
                    state: .failed(
                        error: .Diagnostic(
                            category: .network,
                            detail: "The network connection was lost."
                        )
                    )
                )
                VStack(spacing: 0) {
                    itemFile("01 Harbor Lights.flac", size: 34_100_000)
                    MacFailedTransferRow(
                        entry: .download(op, onRetry: {}),
                        onCancel: {}
                    )
                    itemFile("02 The Long Way Home.flac", size: 38_900_000)
                }
            },
            // `MacItem`, a row's lead, text and trailing end.
            component("mac.component.item.icon-text-trailing", height: 60) {
                MacItem {
                    StatusGlyph(.danger).themeIcon(.medium)
                        .accessibilityHidden(true)
                } content: {
                    Text("Download failed")
                } trail: {
                    Text("2m ago")
                }
            },
            component(
                "mac.component.item.empty-lead-keeps-the-edge",
                height: 100
            ) {
                VStack(alignment: .leading, spacing: ThemeSpace.group) {
                    MacItem {
                        StatusGlyph(.warning).themeIcon(.medium)
                            .accessibilityHidden(true)
                    } content: {
                        Text("Dropbox signed this device out.")
                    }
                    MacItem {
                    } content: {
                        Text("01 Harbor Lights.flac")
                    } trail: {
                        Text("34.1 MB")
                    }
                }
            },
            component("mac.component.item.two-lines", height: 70) {
                MacItem {
                    StatusGlyph(.info).themeIcon(.medium)
                        .accessibilityHidden(true)
                } content: {
                    VStack(alignment: .leading, spacing: 0) {
                        Text("3 uploading")
                        Text("96 MB of 221 MB")
                            .foregroundStyle(Theme.textSecondary)
                    }
                }
            },
            component("mac.component.item.center-lead", height: 60) {
                itemCentered()
            },
            component("mac.component.item.center-trail", height: 60) {
                itemCentered()
            },
            component("mac.component.item.start-lead", height: 60) {
                MacItem(startLead: true) {
                    StatusGlyph(.danger).themeIcon(.medium)
                        .accessibilityHidden(true)
                } content: {
                    Text("Download failed")
                } trail: {
                    Text("2m ago")
                }
            },
            component("mac.component.item.wide", height: 60) {
                MacItem(wide: true) {
                    StatusGlyph(.danger).themeIcon(.medium)
                        .accessibilityHidden(true)
                } content: {
                    Text("Download failed")
                } trail: {
                    Text("2m ago")
                }
            },
        ]
    }

    /// A download's row with its lead or its trailing end set in the middle.
    /// `MacItem` centres both together, so each state is the item centred.
    private static func itemCentered() -> some View {
        MacItem(centered: true) {
            StatusGlyph(.danger).themeIcon(.medium)
                .accessibilityHidden(true)
        } content: {
            Text("Download failed")
        } trail: {
            Text("2m ago")
        }
    }

    /// A stored audio file's row, in the inspector's list, which makes it
    /// a button as it does in the app.
    private static func itemFile(_ name: String, size: UInt64) -> some View {
        AccentSelectionList(
            rows: [
                BridgeStorageInspectorFile(
                    id: name,
                    originalFilename: name,
                    fileSize: size,
                    upload: nil,
                    download: nil,
                    problem: nil
                )
            ],
            id: \.id,
            selection: Binding<String?>.constant(nil)
        ) { row in
            MacFileRow(row: row)
        }
        .frame(height: 32)
    }
}
