import BaeKit
import SwiftUI

@testable import bae

extension ShotScene {
    /// The Storage Manager over the board's twelve releases
    /// (`mac.storage.window*`), in the window sizes the boards draw: the
    /// full one with no release selected, a release selected with its files
    /// in the inspector, the inspector open with nothing selected, and the
    /// smallest window and the narrowed columns with and without the
    /// inspector.
    static let storageManagerWindowScenes: [ShotScene] = [
        ShotScene(
            id: "mac.storage.window",
            size: CGSize(width: 1100, height: 608),
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(width: 1_100, height: 608)
        },
        ShotScene(
            id: "mac.storage.window.release-selected",
            size: CGSize(width: 1100, height: 608),
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(
                width: 1_100,
                height: 608,
                selected: "rel-row-2",
                inspector: true
            )
        },
        ShotScene(
            id: "mac.storage.window.inspector-empty",
            size: CGSize(width: 1100, height: 608),
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(width: 1_100, height: 608, inspector: true)
        },
        ShotScene(
            id: "mac.storage.window.compact",
            size: CGSize(width: 700, height: 348),
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(width: 700, height: 348, selected: "rel-row-2")
        },
        ShotScene(
            id: "mac.storage.window.columns-narrow",
            size: CGSize(width: 940, height: 548),
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(
                width: 940,
                height: 548,
                selected: "rel-row-2",
                inspector: true,
                narrowed: true
            )
        },
        ShotScene(
            id: "mac.storage.window.columns-narrowed",
            size: CGSize(width: 700, height: 348),
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(width: 700, height: 348, narrowed: true)
        },
    ]

    /// The columns the person narrowed the table to on the boards: the
    /// artist, media and date added hidden, and the rest at these widths.
    private static let narrowedColumns: StorageTableLayout = {
        let widths: [StorageTableColumn: CGFloat] = [
            .storage: 240, .files: 44, .size: 76,
        ]
        let layout = StorageTableLayout(
            holding: StorageTableColumn.allCases.map {
                StorageTableLayout.Column(
                    column: $0,
                    width: widths[$0] ?? $0.width,
                    hidden: widths[$0] == nil && $0 != .release
                )
            }
        )
        guard let layout else {
            preconditionFailure("the shot's layout holds every column once")
        }
        return layout
    }()

    /// Preferences that hold `narrowedColumns` as the person's layout, or
    /// none when the table keeps the columns it starts with.
    private static func columnPreferences(
        narrowed: Bool
    ) -> UserDefaults {
        guard
            let defaults = UserDefaults(
                suiteName: narrowed
                    ? "fm.bae.shots.storage-columns-narrowed"
                    : "fm.bae.shots.storage-columns-standard"
            )
        else {
            preconditionFailure("a named defaults suite always opens")
        }
        if narrowed {
            defaults.set(
                narrowedColumns.rawValue,
                forKey: "storageManager.columnLayout"
            )
        }
        else {
            defaults.removeObject(forKey: "storageManager.columnLayout")
        }
        return defaults
    }

    /// The files of the board's selected release, the second of its twelve:
    /// nine tracks, the cover and the cue sheet, 388 MB together.
    private static let boardSelectedFiles: [BridgeFile] = {
        let tracks = [
            ("01 Copper Sky", 43_000_000),
            ("02 Salt Road", 42_100_000),
            ("03 Long Way Down", 41_800_000),
            ("04 Slow Fire", 44_200_000),
            ("05 Wire Fence", 40_900_000),
            ("06 Open Water", 43_700_000),
            ("07 Last Light", 42_500_000),
            ("08 Paper Boats", 43_300_000),
            ("09 Copper Sky (Reprise)", 45_300_000),
        ]
        func file(
            _ name: String,
            _ kind: BridgeFileKind,
            _ size: UInt64,
            contentType: String
        ) -> BridgeFile {
            BridgeFile(
                id: "rel-row-2-\(name)",
                originalFilename: name,
                name: name,
                folder: nil,
                kind: kind,
                fileSize: size,
                contentType: contentType,
                isImage: false,
                audioFormat: nil
            )
        }
        return tracks.map {
            file(
                "\($0.0).flac",
                .audio(format: "FLAC"),
                UInt64($0.1),
                contentType: "audio/flac"
            )
        } + [
            BridgeFile(
                id: "rel-row-2-cover.jpg",
                originalFilename: "cover.jpg",
                name: "cover.jpg",
                folder: nil,
                kind: .image(format: "JPEG"),
                fileSize: 1_200_000,
                contentType: "image/jpeg",
                isImage: true,
                audioFormat: nil
            ),
            file(
                "Copper Sky.cue",
                .cueSheet,
                2_000,
                contentType: "application/x-cue"
            ),
        ]
    }()

    /// The Storage Manager `width` by `height` points as its board draws it
    /// under the title bar, with the real inspector when `inspector`.
    @MainActor
    private static func storageManagerStage(
        width: CGFloat,
        height: CGFloat,
        selected: String? = nil,
        inspector: Bool = false,
        narrowed: Bool = false
    ) -> ShotStage {
        let fixture = StorageManagerPreviewFixture(
            rows: boardStorageRows,
            selectedReleaseId: selected,
            inspectorPresented: inspector,
            downloads: [],
            outputs: [],
            uploads: [],
            queues: boardStorageQueues(pinning: "rel-row-6"),
            files: ["rel-row-2": boardSelectedFiles]
        )
        let streams = BoardTransferStreams(pinning: "rel-row-6")
        let images = coverStore()
        let manager =
            fixture.environment(
                of: MacStorageWindow(
                    initialSelection: fixture.initialSelection,
                    initialInspectorPresented: inspector
                ),
                downloads: streams.downloads,
                outputs: streams.outputs,
                outbox: streams.outbox,
                images: images
            )
            .defaultAppStorage(columnPreferences(narrowed: narrowed))
            .frame(width: width, height: height)
        return ShotStage(manager, images: images) {
            fixture.storageManagerStore.list != nil
        }
    }
}
