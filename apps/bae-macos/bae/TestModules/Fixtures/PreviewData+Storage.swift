import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@testable import MacServices

// Fixtures for the Storage Manager: its transfer/sync queue rows
// (downloads, exports, cloud-outbox uploads) and its release /
// file table cells, plus a seeded `Library` + stores so the whole screen
// renders offline. Generic placeholder names only.
@MainActor
extension PreviewData {
    // MARK: - Enqueue times

    /// An enqueue time `minutes` in the past, as Unix epoch milliseconds —
    /// what the queue rows render as a "2m ago" relative label.
    static func queuedAt(minutesAgo minutes: Int) -> Int64 {
        Int64(ShotClock.now.timeIntervalSince1970 * 1000)
            - Int64(minutes) * 60_000
    }

    // MARK: - Download (pin) queue

    /// The bytes the shots' downloads have moved: the download
    /// queue's active entry, and the storage rows' release pinning.
    static let downloadTransfers: [String: BridgeDownloadTransferProgress] =
        [
            "rel-row-1": BridgeDownloadTransferProgress(
                bytesDone: 140_000_000,
                bytesTotal: 367_000_000,
                fraction: 140.0 / 367.0,
                throughputBps: 12_100_000
            ),
            "rel-row-5": BridgeDownloadTransferProgress(
                bytesDone: 151_000_000,
                bytesTotal: 463_000_000,
                fraction: 151.0 / 463.0,
                throughputBps: 12_100_000
            ),
        ]

    /// One active, one queued, one failed — the three download-row states.
    static let downloadOps: [BridgeDownloadOp] = [
        BridgeDownloadOp(
            releaseId: "rel-row-1",
            kind: .pin,
            fileCount: 12,
            totalSize: 367_000_000,
            release: BridgeQueuedRelease(
                title:
                    "Album Title with an Intentionally Long Descriptive Subtitle"
            ),
            createdAt: queuedAt(minutesAgo: 1),
            state: .active
        ),
        BridgeDownloadOp(
            releaseId: "rel-row-2",
            kind: .pin,
            fileCount: 9,
            totalSize: 210_000_000,
            release: BridgeQueuedRelease(title: "B"),
            createdAt: queuedAt(minutesAgo: 3),
            state: .queued
        ),
        BridgeDownloadOp(
            releaseId: "rel-row-3",
            kind: .pin,
            fileCount: 15,
            totalSize: 512_000_000,
            release: BridgeQueuedRelease(title: "Album Title C"),
            createdAt: queuedAt(minutesAgo: 8),
            state: .failed(
                error: .Diagnostic(
                    category: .network,
                    detail: "The network connection was lost."
                )
            )
        ),
    ]

    /// How far the shots' files being downloaded to be kept have
    /// got: the pinning release's audio, as its inspector shows it.
    static let pinFileTransfers: [String: Double] = [
        pinningFileId("rel-row-5-audio"): 0.42
    ]

    /// The file coven downloads for a storage row release's file.
    static func pinningFileId(_ releaseFileId: String) -> String {
        "pin-\(releaseFileId)"
    }

    /// The shots' download bytes, leaving out every release
    /// `downloads` holds waiting or failed: one not running has moved
    /// nothing.
    @MainActor
    static func downloadStore(
        downloads: [BridgeDownloadOp] = downloadOps
    ) -> DownloadStore {
        let resting = Set(
            downloads.filter {
                if case .active = $0.state {
                    false
                }
                else {
                    true
                }
            }
            .map(\.releaseId)
        )
        return DownloadStore(
            fileShares: .fileShares(
                holding: pinFileTransfers.filter { fileId, _ in
                    !resting.contains {
                        fileId.hasPrefix(pinningFileId($0))
                    }
                }
            ),
            releaseProgress: .downloads(
                holding: downloadTransfers.filter { releaseId, _ in
                    !resting.contains(releaseId)
                }
            )
        )
    }

    // MARK: - Export / save queue

    /// One active save, one queued export, one failed export — the output-row
    /// states across both kinds.
    static let outputOps: [BridgeOutputOp] = [
        BridgeOutputOp(
            releaseId: "rel-row-1",
            targetDir: "/Music/Exports",
            fileCount: 12,
            totalSize: 213_000_000,
            release: BridgeQueuedRelease(title: "Album Title A"),
            createdAt: queuedAt(minutesAgo: 1),
            state: .active,
            kind: .save(presetName: "FLAC")
        ),
        BridgeOutputOp(
            releaseId: "rel-row-2",
            targetDir: "/Music/Exports",
            fileCount: 9,
            totalSize: 340_000_000,
            release: BridgeQueuedRelease(title: "Album Title B"),
            createdAt: queuedAt(minutesAgo: 4),
            state: .queued,
            kind: .export
        ),
        BridgeOutputOp(
            releaseId: "rel-row-3",
            targetDir: "/Music/Exports",
            fileCount: 15,
            totalSize: 512_000_000,
            release: BridgeQueuedRelease(title: "Album Title C"),
            createdAt: queuedAt(minutesAgo: 9),
            state: .failed(
                error: .Diagnostic(
                    category: .network,
                    detail: "Destination folder is not writable."
                )
            ),
            kind: .export
        ),
    ]

    /// The percent the shot's active save has reached.
    static let outputTransfers: [String: UInt8] = ["rel-row-1": 62]

    @MainActor
    static func outputStore() -> OutputStore {
        OutputStore(percents: .exportPercents(holding: outputTransfers))
    }

    // MARK: - Cloud outbox

    /// A release with files in the shots' upload queue: what its row
    /// reads of its upload, and each of its files' uploads by file id.
    public struct PreviewReleaseUpload {
        let releaseId: String
        let upload: BridgeReleaseUpload
        let files: [String: BridgeFileUpload]
    }

    /// The transfer queues a fixture holds work in: each queue's value, `nil`
    /// while it holds none, as each queue's own read answers.
    public struct PreviewStorageQueues: Sendable {
        let uploads: BridgeUploadQueueRun?
        let downloads: BridgeReleaseQueueRun?
        let outputs: BridgeReleaseQueueRun?
    }

    /// One count of a transfer summary, as core words it.
    public static func transferCount(
        _ key: String,
        _ count: UInt64,
        _ stage: BridgeTransferStage
    ) -> BridgeTransferCount {
        BridgeTransferCount(
            label: BridgeCountLabel(key: key, count: count),
            stage: stage
        )
    }

    /// A release whose audio is being sent and whose cover waits its
    /// turn. How far the audio has got is the shot's upload
    /// transfers.
    static let uploadingRelease = PreviewReleaseUpload(
        releaseId: "rel-row-1",
        upload: BridgeReleaseUpload(
            summary: [
                transferCount("core.queue.uploading", 1, .moving),
                transferCount("core.queue.queued_to_upload", 1, .waiting),
            ],
            step: .sending
        ),
        files: [
            "rel-row-1-audio": BridgeFileUpload(
                fileId: "upload-rel-row-1-audio",
                state: .uploading,
                pending: nil
            ),
            "rel-row-1-image": BridgeFileUpload(
                fileId: "upload-rel-row-1-image",
                state: .waiting,
                pending: nil
            ),
        ]
    )

    /// A release whose one file waits its turn.
    static let queuedRelease = PreviewReleaseUpload(
        releaseId: "rel-row-2",
        upload: BridgeReleaseUpload(
            summary: [
                transferCount("core.queue.queued_to_upload", 1, .waiting)
            ],
            step: .queued
        ),
        files: [
            "rel-row-2-audio": BridgeFileUpload(
                fileId: "upload-rel-row-2-audio",
                state: .waiting,
                pending: nil
            )
        ]
    )

    static let defaultUploads = [uploadingRelease, queuedRelease]

    /// `rows`, each release's row reading its upload among `uploads`.
    public static func storageRows(
        _ rows: [BridgeStorageRow],
        uploading uploads: [PreviewReleaseUpload]
    ) -> [BridgeStorageRow] {
        rows.map { row in
            guard
                let upload = uploads.first(where: {
                    $0.releaseId == row.id
                })
            else { return row }
            var row = row
            row.cancelOnly = true
            row.status = .uploading(step: upload.upload.step)
            return row
        }
    }

    /// How far and how fast the shot's uploading release goes: of its
    /// 36.4 MB, the 12.4 MB of its audio sent; and the bytes the files
    /// being sent have moved together.
    static let uploadTransfers: [String: BridgeReleaseUploadTransfer] = [
        "rel-row-1": BridgeReleaseUploadTransfer(
            bar: BridgeUploadBar(
                bytesDone: 12_400_000,
                bytesTotal: 36_400_000,
                fraction: 12.4 / 36.4
            ),
            throughputBps: 3_200_000
        )
    ]

    /// The bytes the shot's files being sent have moved together.
    static let uploadTotal = BridgeUploadTransfer(
        bar: BridgeUploadBar(
            bytesDone: 22_400_000,
            bytesTotal: 57_100_000,
            fraction: 22.4 / 57.1
        ),
        throughputBps: 6_800_000
    )

    /// How far the shot's file being sent has got: 12.4 MB of its
    /// 34 MB.
    static let uploadFileTransfers: [String: Double] = [
        "upload-rel-row-1-audio": 12_400_000 / 34_000_000
    ]

    @MainActor
    static func outboxStore() -> OutboxStore {
        OutboxStore(
            uploadsPaused: false,
            fileShares: .fileShares(holding: uploadFileTransfers),
            releaseProgress: .releaseUploads(holding: uploadTransfers),
            filesBeingSent: .uploadTotal(holding: uploadTotal)
        )
    }

    // MARK: - Storage table rows

    /// `media` as a release summary has it: `nil` for none.
    public nonisolated static func releaseMediaTerms(
        _ media: [BridgeMediaCount]
    ) -> [BridgeFactTerm]? {
        media.isEmpty ? nil : bridgeMediaTerms(media: media)
    }

    /// A release summary, built through the wire type so `ReleaseSummary`'s
    /// real projection runs.
    @MainActor
    public static func storageRelease(
        id: String = "rel-store-1",
        albumId: String = "album-store-1",
        media: [BridgeMediaCount] = PreviewData.media(.cd),
        fileCount: Int64 = 12,
        totalSize: UInt64 = 367_000_000,
        cover: BridgeImageRef? = nil
    ) -> ReleaseSummary {
        ReleaseSummary(
            from: BridgeReleaseSummary(
                id: id,
                albumId: albumId,
                mediaTerms: releaseMediaTerms(media),
                storageActions: [],
                fileCount: fileCount,
                totalSize: totalSize,
                cover: cover
            )
        )
    }

    // MARK: - Whole-screen: seeded list + Library

    /// Dense rows spanning the names, media, storage states, file counts,
    /// and sizes the whole-screen shots must keep readable.
    public static let storageRows: [BridgeStorageRow] = {
        let titles = [
            "Album Title with an Intentionally Long Descriptive Subtitle",
            "B",
            "Album Title C",
            "Two-Disc Archival Collection with Additional Session Material",
            "Live Set",
            "Untitled Recording",
            "Album Title — Expanded Edition",
            "Collection Volume 08",
        ]
        let artists = [
            "Artist Name with Multiple Collaborators and Ensemble Members",
            "A",
            "Artist Name C",
            "Various Artists",
            "Ensemble Name",
            "Unknown Artist",
        ]
        let media: [[BridgeMediaCount]] = [
            PreviewData.media(.cd), PreviewData.media(.vinyl, 2),
            PreviewData.media(.cassette), PreviewData.media(.miniDisc),
            PreviewData.media(.digital), [],
        ]

        return (1...28)
            .map { index in
                let isRemote = index % 3 != 0
                let pinned = isRemote && index % 4 == 0
                let pinning = index == 5
                let queued = index == 7
                let failed = index == 10
                return storageRow(
                    index: index,
                    title: titles[(index - 1) % titles.count],
                    artist: artists[(index - 1) % artists.count],
                    year: index % 7 == 0 ? nil : Int32(1980 + index),
                    media: media[(index - 1) % media.count],
                    transitioning: pinning,
                    status: pinning
                        ? .pinning(step: .running)
                        : queued
                            ? .pinning(step: .queued)
                            : failed
                                ? .downloadFailed(
                                    error: .Diagnostic(
                                        category: .network,
                                        detail:
                                            "The network connection was lost"
                                    )
                                )
                                : isRemote
                                    ? (pinned ? .pinned : .inStorage)
                                    : .onOneDevice,
                    fileCount: Int64(1 + index % 24),
                    totalSize: UInt64(48_000_000 + index * 83_000_000)
                )
            }
    }()

    /// The storage row of release `rel-row-<index>`, on album
    /// `album-row-<index>`, added `index` days after a fixed day, whose
    /// release offers `actions`.
    public static func storageRow(
        index: Int,
        title: String,
        artist: String,
        year: Int32? = 2021,
        media: [BridgeMediaCount] = PreviewData.media(.cd),
        transitioning: Bool = false,
        status: BridgeStorageRowStatus,
        actions: [BridgeReleaseStorageAction] = [],
        fileCount: Int64 = 12,
        totalSize: UInt64 = 210_000_000
    ) -> BridgeStorageRow {
        let releaseId = "rel-row-\(index)"
        let albumId = "album-row-\(index)"
        return BridgeStorageRow(
            release: BridgeReleaseSummary(
                id: releaseId,
                albumId: albumId,
                mediaTerms: releaseMediaTerms(media),
                storageActions: actions,
                fileCount: fileCount,
                totalSize: totalSize,
                cover: nil
            ),
            album: BridgeAlbum(
                id: albumId,
                title: title,
                year: year,
                isCompilation: false,
                artistLine: .named(artist),
                primaryReleaseId: releaseId,
                cover: nil
            ),
            status: status,
            cancelOnly: transitioning,
            dateAdded: Date(
                timeIntervalSince1970: 1_700_000_000 + Double(index)
                    * 86_400
            )
        )
    }

    /// A `Library` whose storage reads serve the fixture rows and nothing
    /// else — enough for `MacStorageWindow`'s own `rebuildList()` to
    /// populate the table.
    /// The fixture's library, its reads answered off the main thread and
    /// counted in `answers`. The selection read answers a set of several
    /// releases with its entry in `selections`. With `loading`, the list
    /// counts that many more rows than `rows` holds and no page of them
    /// lands, so each draws its placeholder; `unloadedSize` is what those
    /// rows' releases add to the list's total size. `queues` replaces the transfer queues derived from
    /// `downloads`, `outputs` and `uploads`.
    static func storageLibrary(
        answers: UnansweredCount,
        rows: [BridgeStorageRow] = storageRows,
        downloads: [BridgeDownloadOp] = downloadOps,
        outputs: [BridgeOutputOp] = outputOps,
        uploads: [PreviewReleaseUpload] = defaultUploads,
        selections: [Set<String>: BridgeStorageSelection] = [:],
        loading: Int = 0,
        unloadedSize: UInt64 = 0,
        queues: PreviewStorageQueues? = nil
    ) -> Library {
        let rows = storageRows(rows, uploading: uploads)
        let queues =
            queues
            ?? storageQueues(
                downloads: downloads,
                outputs: outputs,
                uploads: uploads
            )
        let totalSize = rows.reduce(unloadedSize) {
            $0 + $1.release.totalSize
        }
        return Library(
            storageManagerReads: StorageManagerReads(
                storageList: { _, _, search in
                    let extra = BridgeTransfersListCountExtra.storage(
                        totalSize: totalSize,
                        searching: !search.isEmpty
                    )
                    return loading > 0
                        ? loadingStorageList(
                            rows: rows,
                            loading: loading,
                            extra: extra
                        )
                        : .fixed(
                            rows,
                            answers: answers,
                            extra: .transfers(extra)
                        )
                },
                storageSelection: { _, _ in
                    .fixed(answers: answers) { ids in
                        selections[ids] ?? storageSelection(ids, in: rows)
                    }
                },
                storageUploadQueue: { .fixed(queues.uploads) },
                storageDownloadQueue: { .fixed(queues.downloads) },
                storageOutputQueue: { .fixed(queues.outputs) }
            )
        )
    }

    /// The fixture's inspector reads, answered off the main thread and
    /// counted in `answers`: each row's release with its entry in
    /// `downloads`, `outputs` and `uploads`, and each of its files: the two a
    /// release has unless `files` names its own. An entry in `inspectors`
    /// replaces that release's inspector. Each read of a release fails with
    /// `inspectorFailure` and each read of a file with `fileFailure`, when
    /// given.
    static func storageReads(
        answers: UnansweredCount,
        rows: [BridgeStorageRow] = storageRows,
        downloads: [BridgeDownloadOp] = downloadOps,
        outputs: [BridgeOutputOp] = outputOps,
        uploads: [PreviewReleaseUpload] = defaultUploads,
        files: [String: [BridgeFile]] = [:],
        inspectors replaced: [String: BridgeStorageInspector] = [:],
        inspectorFailure: BridgeError? = nil,
        fileFailure: BridgeError? = nil
    ) -> StorageReads {
        let rows = storageRows(rows, uploading: uploads)
        let releases = rows.map { row in
            let (audioFile, imageFile) = storageReleaseFiles(for: row)
            return (row: row, files: files[row.id] ?? [audioFile, imageFile])
        }
        let inspectors = storageInspectors(
            releases: releases,
            downloads: downloads,
            outputs: outputs,
            uploads: uploads
        )
        .merging(replaced) { _, replacement in replacement }
        return StorageReads(
            storageInspector: {
                .fixed(answers: answers) { request in
                    // Core reads a release when the list has exactly one of
                    // the selected ones.
                    let held = rows.filter { request.selected.contains($0.id) }
                    guard held.count == 1, let row = held.first else {
                        return nil
                    }
                    if let inspectorFailure { throw inspectorFailure }
                    return inspectors[row.id]
                }
            },
            storageFile: {
                .fixed(answers: answers) { fileId in
                    if let fileFailure { throw fileFailure }
                    return releases.lazy.flatMap { $0.files }
                        .first { $0.id == fileId }
                }
            }
        )
    }

    /// A list that has counted `loading` more rows than `rows`, whose first
    /// page holds `rows` and whose other rows no page delivers, as a list is
    /// while its next pages are on the way.
    nonisolated private static func loadingStorageList(
        rows: [BridgeStorageRow],
        loading: Int,
        extra: BridgeTransfersListCountExtra
    ) -> BridgeListQueries<BridgeStorageRow> {
        BridgeListQueries(
            view: { _ in
                ListViewQuery(
                    setVisible: { _ in },
                    values: PulledValues<ListViewAnswer<BridgeStorageRow>>
                        .fixed(
                            ListViewAnswer(
                                window: ListViewDelivery(
                                    start: 0,
                                    rows: rows
                                )
                            )
                        )
                )
            },
            count: {
                PulledValues<LibraryListCount>
                    .fixed(
                        LibraryListCount(
                            rows: UInt64(rows.count + loading),
                            items: UInt64(rows.count + loading),
                            extra: .transfers(extra)
                        )
                    )
            }
        )
    }

    /// Each row's release as the inspector shows it, with its files and its
    /// entry in `downloads`, `outputs` and `uploads`, by release id.
    private static func storageInspectors(
        releases: [(row: BridgeStorageRow, files: [BridgeFile])],
        downloads: [BridgeDownloadOp],
        outputs: [BridgeOutputOp],
        uploads: [PreviewReleaseUpload]
    ) -> [String: BridgeStorageInspector] {
        Dictionary(
            uniqueKeysWithValues: releases.map { row, files in
                (
                    row.id,
                    storageInspector(
                        row: row,
                        files: files,
                        download: downloads.first {
                            $0.releaseId == row.release.id
                        },
                        output: outputs.first {
                            $0.releaseId == row.release.id
                        },
                        upload: uploads.first {
                            $0.releaseId == row.release.id
                        }
                    )
                )
            }
        )
    }

    /// Core's answer for no release or the one release `ids` names among
    /// `rows`: core answers one release as the sole one, with its own
    /// actions, offering only cancelling while it is transitioning. A shot
    /// that selects several releases passes core's answer for them in
    /// `selections`.
    nonisolated private static func storageSelection(
        _ ids: Set<String>,
        in rows: [BridgeStorageRow]
    ) -> BridgeStorageSelection {
        precondition(
            ids.count <= 1,
            "no answer in `selections` for the releases \(ids)"
        )
        guard let row = rows.first(where: { ids.contains($0.id) }) else {
            return BridgeStorageSelection(asked: Array(ids), held: nil)
        }
        return BridgeStorageSelection(
            asked: [row.id],
            held: BridgeHeldStorageSelection(
                releaseIds: [row.id],
                releaseCount: 1,
                sole: BridgeStorageSoleRelease(
                    releaseId: row.id,
                    albumTitle: row.album.title
                ),
                actions: row.release.storageActions,
                cancelOnly: row.cancelOnly
            )
        )
    }

    /// The queues holding the fixture's entries, as core's list value
    /// names them: each running, the serial ones at their active entry.
    private static func storageQueues(
        downloads: [BridgeDownloadOp],
        outputs: [BridgeOutputOp],
        uploads: [PreviewReleaseUpload]
    ) -> PreviewStorageQueues {
        PreviewStorageQueues(
            uploads: uploads.isEmpty
                ? nil : BridgeUploadQueueRun(wait: nil, paused: false),
            downloads: downloads.isEmpty
                ? nil
                : BridgeReleaseQueueRun(
                    wait: nil,
                    paused: false,
                    active: downloads.first {
                        if case .active = $0.state {
                            true
                        }
                        else {
                            false
                        }
                    }?
                    .releaseId
                ),
            outputs: outputs.isEmpty
                ? nil
                : BridgeReleaseQueueRun(
                    wait: nil,
                    paused: false,
                    active: outputs.first {
                        if case .active = $0.state {
                            true
                        }
                        else {
                            false
                        }
                    }?
                    .releaseId
                )
        )
    }

    /// What core's inspector read delivers for the release of `row`: its
    /// `files` beside its queue entries. While its download is queued or runs,
    /// its images are kept, and its audio downloads while the download runs
    /// and waits while it waits its turn, as core counts them.
    private static func storageInspector(
        row: BridgeStorageRow,
        files: [BridgeFile],
        download: BridgeDownloadOp?,
        output: BridgeOutputOp?,
        upload: PreviewReleaseUpload?
    ) -> BridgeStorageInspector {
        let pinning: Bool
        let downloading: Bool
        switch download?.state {
        case .active: (pinning, downloading) = (true, true)
        case .queued: (pinning, downloading) = (true, false)
        case .waiting, .failed, nil: (pinning, downloading) = (false, false)
        }
        let pin = { (file: BridgeFile) -> BridgeFileDownload? in
            guard pinning else { return nil }
            if file.isImage { return .done }
            return downloading
                ? .downloading(kind: .pin, fileId: pinningFileId(file.id))
                : .waiting(kind: .pin)
        }
        var transfers: [BridgeStorageInspectorTransfer] = []
        if let download {
            transfers.append(inspectorDownload(download))
        }
        if let output {
            transfers.append(.output(operation: output))
        }
        if let upload {
            transfers.append(
                .upload(
                    release: BridgeInspectedRelease(
                        id: upload.releaseId,
                        title: row.album.title,
                        fileCount: UInt64(row.release.fileCount),
                        totalSize: row.release.totalSize
                    ),
                    upload: upload.upload
                )
            )
        }
        return BridgeStorageInspector(
            releaseId: row.id,
            transfers: transfers,
            waitingFile: nil,
            hasFiles: row.release.fileCount > 0,
            files: files.map {
                inspectorFile($0, upload: upload, download: pin($0))
            }
        )
    }

    /// The inspector's entry for `download`. While it is queued or runs, its
    /// summary counts the release's one image as kept and its one audio file
    /// as downloading or waiting; core leaves out a zero count.
    private static func inspectorDownload(_ download: BridgeDownloadOp)
        -> BridgeStorageInspectorTransfer
    {
        let audio: (key: String, stage: BridgeTransferStage)? =
            switch download.state {
            case .active: ("core.queue.pinning", .moving)
            case .queued: ("core.queue.queued_to_pin", .waiting)
            case .waiting, .failed: nil
            }
        return .download(
            operation: download,
            summary: audio.map {
                [
                    transferCount($0.key, 1, $0.stage),
                    transferCount("core.queue.pinned", 1, .done),
                ]
            }
        )
    }

    /// `file` as core's inspector read delivers it: beside its upload and
    /// pin, with nothing wrong with its original.
    private static func inspectorFile(
        _ file: BridgeFile,
        upload: PreviewReleaseUpload?,
        download: BridgeFileDownload?
    ) -> BridgeStorageInspectorFile {
        BridgeStorageInspectorFile(
            id: file.id,
            originalFilename: file.originalFilename,
            fileSize: file.fileSize,
            upload: upload?.files[file.id],
            download: download,
            problem: nil
        )
    }

    /// The format of every storage row release's audio file.
    private static let storageAudioFormat = BridgeAudioFormat(
        codec: "FLAC",
        sampleRateHz: 44_100,
        bitsPerSample: 16,
        bitrateKbps: nil,
        channels: 2
    )

    /// A storage row release's audio file and its cover.
    private static func storageReleaseFiles(
        for row: BridgeStorageRow
    ) -> (audio: BridgeFile, image: BridgeFile) {
        (
            BridgeFile(
                id: "\(row.id)-audio",
                originalFilename: "01 Track Title.flac",
                name: "01 Track Title.flac",
                folder: nil,
                kind: .audio(format: "FLAC"),
                fileSize: 34_000_000,
                contentType: "audio/flac",
                isImage: false,
                audioFormat: storageAudioFormat
            ),
            BridgeFile(
                id: "\(row.id)-image",
                originalFilename: "cover.jpg",
                name: "cover.jpg",
                folder: nil,
                kind: .image(format: "JPEG"),
                fileSize: 2_400_000,
                contentType: "image/jpeg",
                isImage: true,
                audioFormat: nil
            )
        )
    }
}

extension Library {
}
