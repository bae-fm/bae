import BaeKit
import SwiftUI

@testable import bae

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
            state: .failed(error: "The network connection was lost.")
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
            state: .failed(error: "Destination folder is not writable."),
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
    struct PreviewReleaseUpload {
        let releaseId: String
        let upload: BridgeReleaseUpload
        let files: [String: BridgeFileUpload]
    }

    /// The transfer queues a fixture holds work in: each queue's value, `nil`
    /// while it holds none, as each queue's own read answers.
    struct PreviewStorageQueues {
        let uploads: BridgeUploadQueueRun?
        let downloads: BridgeReleaseQueueRun?
        let outputs: BridgeReleaseQueueRun?
    }

    /// One count of a transfer summary, as core words it.
    static func transferCount(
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
            progress: BridgeUploadProgress(
                queued: 1,
                uploading: 1,
                activity: .uploading
            ),
            summary: [
                transferCount("core.queue.uploading", 1, .moving),
                transferCount("core.queue.queued_to_upload", 1, .waiting),
            ],
            missing: nil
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
            progress: BridgeUploadProgress(
                queued: 1,
                uploading: 0,
                activity: .queued
            ),
            summary: [
                transferCount("core.queue.queued_to_upload", 1, .waiting)
            ],
            missing: nil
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
    static func storageRows(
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
            row.release.upload = upload.upload
            row.release.transitioning = true
            row.status = .uploading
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

    /// A release summary in a chosen storage state, built through the wire
    /// type so `ReleaseSummary`'s real projection runs. `transitioning` seeds a
    /// download that holds the release.
    @MainActor
    static func storageRelease(
        id: String = "rel-store-1",
        albumId: String = "album-store-1",
        media: [BridgeMediaCount] = PreviewData.media(.cd),
        storageState: BridgeReleaseStorageState = .inStorage(pinned: false),
        transitioning: Bool = false,
        upload: BridgeReleaseUpload? = nil,
        fileCount: Int64 = 12,
        totalSize: UInt64 = 367_000_000,
        cover: BridgeImageRef? = nil
    ) -> ReleaseSummary {
        ReleaseSummary(
            from: BridgeReleaseSummary(
                id: id,
                albumId: albumId,
                media: media,
                mediaTerms: bridgeMediaTerms(media: media),
                storageState: storageState,
                storageActions: [],
                upload: upload,
                transitioning: upload != nil || transitioning,
                fileCount: fileCount,
                totalSize: totalSize,
                cover: cover
            )
        )
    }

    // MARK: - Whole-screen: seeded list + Library

    /// Dense rows spanning the names, media, storage states, file counts,
    /// and sizes the whole-screen shots must keep readable.
    static let storageRows: [BridgeStorageRow] = {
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
                    storageState: isRemote
                        ? .inStorage(pinned: pinned) : .onOneDevice,
                    transitioning: pinning,
                    status: pinning
                        ? .pinning(step: .running)
                        : queued
                            ? .pinning(step: .queued)
                            : failed
                                ? .downloadFailed(
                                    error: "The network connection was lost"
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
    /// `album-row-<index>`, added `index` days after a fixed day.
    private static func storageRow(
        index: Int,
        title: String,
        artist: String,
        year: Int32? = 2021,
        media: [BridgeMediaCount] = PreviewData.media(.cd),
        storageState: BridgeReleaseStorageState,
        transitioning: Bool = false,
        status: BridgeStorageRowStatus,
        upload: BridgeReleaseUpload? = nil,
        fileCount: Int64 = 12,
        totalSize: UInt64 = 210_000_000
    ) -> BridgeStorageRow {
        let releaseId = "rel-row-\(index)"
        let albumId = "album-row-\(index)"
        return BridgeStorageRow(
            release: BridgeReleaseSummary(
                id: releaseId,
                albumId: albumId,
                media: media,
                mediaTerms: bridgeMediaTerms(media: media),
                storageState: storageState,
                storageActions: [],
                upload: upload,
                transitioning: upload != nil || transitioning,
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
            cancelOnly: upload != nil || transitioning,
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
    /// lands, so each draws its placeholder. `queues` replaces the transfer queues derived from
    /// `downloads`, `outputs` and `uploads`.
    static func storageLibrary(
        answers: UnansweredCount,
        rows: [BridgeStorageRow] = storageRows,
        downloads: [BridgeDownloadOp] = downloadOps,
        outputs: [BridgeOutputOp] = outputOps,
        uploads: [PreviewReleaseUpload] = defaultUploads,
        selections: [Set<String>: BridgeStorageSelection] = [:],
        loading: Int = 0,
        queues: PreviewStorageQueues? = nil
    ) -> Library {
        let rows = storageRows(rows, uploading: uploads)
        let details = Dictionary(
            uniqueKeysWithValues: rows.map { row in
                (row.id, storageReleaseDetail(for: row))
            }
        )
        let queues =
            queues
            ?? storageQueues(
                downloads: downloads,
                outputs: outputs,
                uploads: uploads
            )
        let totalSize = rows.reduce(UInt64(0)) { $0 + $1.release.totalSize }
        return Library(
            releaseDetail: { .fixed(answers: answers) { details[$0] } },
            storageManagerReads: StorageManagerReads(
                storageList: { _, _, search in
                    let extra = BridgeListCountExtra.storage(
                        totalSize: totalSize,
                        searching: !search.isEmpty
                    )
                    return loading > 0
                        ? loadingStorageList(
                            rows: rows,
                            loading: loading,
                            extra: extra
                        )
                        : .fixed(rows, answers: answers, extra: extra)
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
    /// release has unless `files` names its own.
    static func storageReads(
        answers: UnansweredCount,
        rows: [BridgeStorageRow] = storageRows,
        downloads: [BridgeDownloadOp] = downloadOps,
        outputs: [BridgeOutputOp] = outputOps,
        uploads: [PreviewReleaseUpload] = defaultUploads,
        files: [String: [BridgeFile]] = [:]
    ) -> StorageReads {
        let rows = storageRows(rows, uploading: uploads)
        let files = Dictionary(
            uniqueKeysWithValues: rows.map { row in
                let (audioFile, imageFile) = storageReleaseFiles(for: row)
                return (row.id, files[row.id] ?? [audioFile, imageFile])
            }
        )
        let inspectors = storageInspectors(
            rows: rows,
            files: files,
            downloads: downloads,
            outputs: outputs,
            uploads: uploads
        )
        return StorageReads(
            storageInspector: {
                .fixed(answers: answers) { inspectors[$0] }
            },
            storageFile: {
                .fixed(answers: answers) { fileId in
                    files.values.lazy.flatMap(\.self)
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
        extra: BridgeListCountExtra
    ) -> BridgeListQueries<BridgeStorageRow> {
        BridgeListQueries(
            view: { _, _ in
                ListViewQuery(
                    setVisible: { _, _ in },
                    values: PulledValues<ListViewDelivery<BridgeStorageRow>>
                        .fixed(ListViewDelivery(start: 0, rows: rows))
                )
            },
            count: {
                PulledValues<BridgeListCount>
                    .fixed(
                        BridgeListCount(
                            rows: UInt64(rows.count + loading),
                            items: UInt64(rows.count + loading),
                            extra: extra
                        )
                    )
            }
        )
    }

    /// Each row's release as the inspector shows it, with its entry in
    /// `downloads`, `outputs` and `uploads`, by release id. `files` holds
    /// each row's release's files.
    private static func storageInspectors(
        rows: [BridgeStorageRow],
        files: [String: [BridgeFile]],
        downloads: [BridgeDownloadOp],
        outputs: [BridgeOutputOp],
        uploads: [PreviewReleaseUpload]
    ) -> [String: BridgeStorageInspector] {
        Dictionary(
            uniqueKeysWithValues: rows.map { row in
                (
                    row.id,
                    storageInspector(
                        row: row,
                        files: files[row.id] ?? [],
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
            return BridgeStorageSelection(
                asked: Array(ids),
                selected: [],
                sole: nil,
                selectionActions: [],
                cancelOnly: false
            )
        }
        return BridgeStorageSelection(
            asked: [row.id],
            selected: [row.id],
            sole: BridgeStorageSoleRelease(
                releaseId: row.id,
                albumTitle: row.album.title
            ),
            selectionActions: row.release.storageActions,
            cancelOnly: row.release.transitioning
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
                ? nil : BridgeUploadQueueRun(wait: nil),
            downloads: downloads.isEmpty
                ? nil
                : BridgeReleaseQueueRun(
                    wait: nil,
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
    /// `files` beside its queue entries. While its download waits or runs,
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
        case .failed, nil: (pinning, downloading) = (false, false)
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
            // Core leaves out a zero count; the fixture's release has
            // one image kept and one audio file downloading or waiting.
            transfers.append(
                .download(
                    operation: download,
                    summary: pinning
                        ? [
                            downloading
                                ? transferCount(
                                    "core.queue.pinning",
                                    1,
                                    .moving
                                )
                                : transferCount(
                                    "core.queue.queued_to_pin",
                                    1,
                                    .waiting
                                ),
                            transferCount("core.queue.pinned", 1, .done),
                        ] : nil
                )
            )
        }
        if let output {
            transfers.append(.output(operation: output))
        }
        if let upload {
            transfers.append(
                .upload(
                    releaseId: upload.releaseId,
                    title: row.album.title,
                    fileCount: UInt64(row.release.fileCount),
                    totalSize: row.release.totalSize,
                    upload: upload.upload
                )
            )
        }
        return BridgeStorageInspector(
            transfers: transfers,
            files: files.map {
                inspectorFile($0, upload: upload, download: pin($0))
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

    private static func storageReleaseDetail(
        for row: BridgeStorageRow
    ) -> BridgeRelease {
        let audioFormat = storageAudioFormat
        let (audioFile, imageFile) = storageReleaseFiles(for: row)
        let files = [audioFile, imageFile]
        let facts = PreviewData.pressingFacts(media: row.release.media)
        return BridgeRelease(
            id: row.release.id,
            albumId: row.release.albumId,
            name: .named(name: row.album.title),
            editionTerms: bridgeEditionTerms(
                year: nil,
                labels: [],
                area: facts.area
            ),
            facts: facts,
            mediaTerms: bridgeMediaTerms(media: facts.media),
            pressingDetails: bridgePressingDetails(facts: facts),
            storageState: row.release.storageState,
            storageActions: row.release.storageActions,
            upload: row.release.upload,
            transitioning: row.release.transitioning,
            sourceAudio: .uniform(
                descriptor: BridgeSourceAudioDescriptor(
                    layout: .file,
                    format: audioFormat
                )
            ),
            otherFiles: [],
            hasOtherFiles: false,
            imageFiles: [imageFile],
            galleryItems: [],
            galleryItemCount: 0,
            playability: .playable,
            offersPlayback: true,
            showsTransferLines: false,
            moveToThisDevice: nil,
            downloadStatus: nil,
            records: [],
            hasRecords: false,
            totalDuration: nil,
            fileCount: Int64(files.count),
            totalSize: files.reduce(UInt64(0)) { $0 + $1.fileSize },
            cover: row.release.cover
        )
    }
}

extension Library {
}
