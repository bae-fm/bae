import BaeKit
import SwiftUI

@testable import Fixtures
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness
@testable import StorageCells
@testable import StorageManager

extension ShotScene {
    /// The Storage Manager over the board's twelve releases
    /// (`mac.storage.window*`), in the window sizes the boards draw: the
    /// full one with no release selected, a release selected with its files
    /// in the inspector, the inspector open with nothing selected, and the
    /// smallest window and the narrowed columns with and without the
    /// inspector, and the one whose files upload.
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
            id: "mac.storage.window.uploading-inspector",
            size: CGSize(width: 1100, height: 608),
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(
                width: 1_100,
                height: 608,
                selected: "rel-row-4",
                inspector: true,
                files: ["rel-row-4": uploadingFiles.files],
                uploads: [uploadingFiles.upload],
                fileShares: uploadingFiles.shares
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
                columns: .narrowed
            )
        },
        ShotScene(
            id: "mac.storage.window.columns-narrowed",
            size: CGSize(width: 700, height: 348),
            frame: .window(title: "Storage Manager", titleBar: .themed)
        ) {
            storageManagerStage(width: 700, height: 348, columns: .narrowed)
        },
    ]

    /// The column widths a board draws in place of the ones the table starts
    /// with; a column a case leaves out is hidden.
    enum BoardColumns: String {
        /// The artist, media and date added hidden, as the person narrowed
        /// the table.
        case narrowed
        /// Every column, with the storage column wide.
        case everyState

        var widths: [StorageTableColumn: CGFloat] {
            switch self {
            case .narrowed: [.storage: 240, .files: 44, .size: 76]
            case .everyState:
                [
                    .artist: 140, .media: 60, .storage: 340, .files: 50,
                    .size: 80, .dateAdded: 100, .release: 200,
                ]
            }
        }
    }

    /// Preferences that hold `columns` as the person's layout, or none when
    /// the table keeps the columns it starts with.
    private static func columnPreferences(
        _ columns: BoardColumns?
    ) -> UserDefaults {
        let name = columns?.rawValue ?? "standard"
        guard
            let defaults = UserDefaults(
                suiteName: "fm.bae.shots.storage-columns-\(name)"
            )
        else {
            preconditionFailure("a named defaults suite always opens")
        }
        guard let widths = columns?.widths else {
            defaults.removeObject(forKey: "storageManager.columnLayout")
            return defaults
        }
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
        defaults.set(layout.rawValue, forKey: "storageManager.columnLayout")
        return defaults
    }

    /// The files of the board's selected release, the second of its twelve:
    /// nine tracks, the cover and the cue sheet, 388 MB together.
    static let boardSelectedFiles: [BridgeFile] = {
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

    /// The files of the board's uploading release, the fourth of its twelve:
    /// two discs of ten tracks, the cover, a cue sheet for each disc and a
    /// rip log, 24 files and 902 MB. The first twelve tracks and the four
    /// other files are stored, the thirteenth track is being sent, 70
    /// percent of it so far, and the other seven wait their turn: 559 MB of
    /// the 902 are sent.
    struct UploadingRelease {
        let files: [BridgeFile]
        let upload: PreviewData.PreviewReleaseUpload
        /// How much of each file being sent has gone, by its upload's file id.
        let shares: [String: Double]
    }

    static let uploadingFiles: UploadingRelease = {
        struct Entry {
            let name: String
            let size: UInt64
            let kind: BridgeFileKind
        }
        let entries = [
            Entry(
                name: "01 Harbor Lights.flac",
                size: 41_200_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "02 The Long Way Home.flac",
                size: 46_800_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "03 Second Floor.flac",
                size: 43_500_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "04 Low Tide Hours.flac",
                size: 39_900_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "05 Salt and Rope.flac",
                size: 45_100_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "06 Night Ferry.flac",
                size: 44_700_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "07 Quiet Engines.flac",
                size: 42_600_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "08 Lantern Row.flac",
                size: 47_300_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "09 Cold Water Song.flac",
                size: 43_000_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "10 Breakwater.flac",
                size: 45_900_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "11 Morning Static.flac",
                size: 44_200_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "12 Tin Roof.flac",
                size: 43_980_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "13 Slow Signal.flac",
                size: 42_300_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "14 The Last Tram.flac",
                size: 48_200_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "15 Gravel Road.flac",
                size: 46_100_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "16 Harvest Light.flac",
                size: 47_900_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "17 Distant Fields.flac",
                size: 45_600_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "18 Open Window.flac",
                size: 49_300_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "19 Winter Coast.flac",
                size: 46_700_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "20 Homecoming.flac",
                size: 46_510_000,
                kind: .audio(format: "FLAC")
            ),
            Entry(
                name: "cover.jpg",
                size: 1_200_000,
                kind: .image(format: "JPEG")
            ),
            Entry(name: "Field Recordings 1.cue", size: 2_000, kind: .cueSheet),
            Entry(name: "Field Recordings 2.cue", size: 2_000, kind: .cueSheet),
            Entry(name: "Field Recordings.log", size: 6_000, kind: .ripLog),
        ]
        let files = entries.map { entry in
            BridgeFile(
                id: "rel-row-4-\(entry.name)",
                originalFilename: entry.name,
                name: entry.name,
                folder: nil,
                kind: entry.kind,
                fileSize: entry.size,
                contentType: "application/octet-stream",
                isImage: false,
                audioFormat: nil
            )
        }
        func upload(
            _ file: BridgeFile,
            _ state: BridgeUploadFileState
        ) -> (String, BridgeFileUpload) {
            (
                file.id,
                BridgeFileUpload(
                    fileId: "upload-\(file.id)",
                    state: state,
                    pending: nil
                )
            )
        }
        let sending =
            [upload(files[12], .uploading)]
            + files[13..<20].map { upload($0, .waiting) }
        return UploadingRelease(
            files: files,
            upload: PreviewData.PreviewReleaseUpload(
                releaseId: "rel-row-4",
                upload: BridgeReleaseUpload(
                    progress: BridgeUploadProgress(
                        queued: 7,
                        uploading: 1,
                        activity: .uploading
                    ),
                    summary: [
                        PreviewData.transferCount(
                            "core.queue.uploading",
                            1,
                            .moving
                        ),
                        PreviewData.transferCount(
                            "core.queue.queued_to_upload",
                            7,
                            .waiting
                        ),
                        PreviewData.transferCount(
                            "core.queue.stored",
                            16,
                            .done
                        ),
                    ],
                    missing: nil
                ),
                files: Dictionary(uniqueKeysWithValues: sending)
            ),
            shares: ["upload-\(files[12].id)": 0.7]
        )
    }()

    /// The Storage Manager `width` by `height` points as its board draws it
    /// under the title bar, with the real inspector when `inspector`.
    @MainActor
    static func storageManagerStage(
        width: CGFloat,
        height: CGFloat,
        selected: String? = nil,
        inspector: Bool = false,
        columns: BoardColumns? = nil,
        files: [String: [BridgeFile]] = ["rel-row-2": boardSelectedFiles],
        uploads: [PreviewData.PreviewReleaseUpload] = [],
        fileShares: [String: Double] = [:],
        rows: [BridgeStorageRow] = boardStorageRows,
        filter: BridgeStorageFilter = .all,
        search: String = "",
        downloads: [BridgeDownloadOp] = [],
        loading: Int = 0,
        unloadedSize: UInt64 = 0,
        selectedFile: String? = nil,
        inspectors: [String: BridgeStorageInspector] = [:],
        uploadsWait: BridgeUploadQueueWait? = nil,
        streams replaced: BoardTransferStreams? = nil,
        pinning: String = "rel-row-6",
        contextMenu: StorageContextMenu? = nil
    ) -> ShotStage {
        let fixture = StorageManagerPreviewFixture(
            rows: rows,
            search: search,
            selectedReleaseId: selected,
            inspectorPresented: inspector,
            downloads: downloads,
            outputs: [],
            uploads: uploads,
            loading: loading,
            unloadedSize: unloadedSize,
            queues: boardStorageQueues(
                pinning: pinning,
                uploadsWait: uploadsWait
            ),
            files: files,
            inspectors: inspectors
        )
        let streams =
            replaced
            ?? BoardTransferStreams(
                pinning: "rel-row-6",
                fileShares: fileShares
            )
        let images = coverStore()
        let window = MacStorageWindow(
            initialFilter: filter,
            initialSearch: fixture.initialSearch,
            initialSelection: fixture.initialSelection,
            initialInspectorPresented: inspector
        ) {
            StorageInspector(initialSelectedFileId: selectedFile)
        }
        let manager =
            fixture.environment(
                of: window,
                downloads: streams.downloads,
                outputs: streams.outputs,
                outbox: streams.outbox,
                images: images
            )
            .defaultAppStorage(columnPreferences(columns))
            .frame(width: width, height: height)
        return ShotStage(
            opening(contextMenu, over: manager),
            images: images,
            isReady: { fixture.storageManagerStore.list != nil },
            // A selected file's row is on screen, as after a click on it.
            isDrawn: { host in
                (selectedFile == nil || scrollFilesToEnd(in: host))
                    && (contextMenu?.open(over: host) ?? true)
            }
        )
    }

    /// `window` with `menu` open over it, when there is one.
    @MainActor
    private static func opening(
        _ menu: StorageContextMenu?,
        over window: some View
    ) -> AnyView {
        guard let menu else { return AnyView(window) }
        return AnyView(
            OverWindow.menu(
                StorageContextMenuFace(menu: menu),
                at: menu.origin,
                over: window
            )
        )
    }

    /// Scrolls the inspector's file list under `host` to its last row, and
    /// returns whether it stands there.
    @MainActor
    private static func scrollFilesToEnd(in host: NSView) -> Bool {
        var views = [host]
        while let view = views.popLast() {
            views.append(contentsOf: view.subviews)
            guard let scrollView = view as? NSScrollView,
                let document = scrollView.documentView,
                // The inspector's list, at the window's trailing edge.
                scrollView.convert(scrollView.bounds, to: host).minX > 600
            else { continue }
            let clip = scrollView.contentView
            let end =
                document.frame.height + clip.contentInsets.bottom
                - clip.bounds.height
            if abs(clip.bounds.origin.y - end) >= 0.5 {
                clip.setBoundsOrigin(NSPoint(x: 0, y: end))
                scrollView.reflectScrolledClipView(clip)
                return false
            }
            return true
        }
        return false
    }
}
