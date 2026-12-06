import BaeKit
import SwiftUI

@testable import bae

// Fixtures for the album detail's shots and tests: a shot album as its
// detail read returns it, its primary release, one track, and a release in a
// chosen storage state.

extension PreviewData {
    /// The shot albums by id.
    static let albumDetails: [String: PreviewAlbum] = Dictionary(
        uniqueKeysWithValues: albumDetailList.map { ($0.album.id, $0) }
    )

    /// One shot album as its detail read returns it. Fails loud when
    /// the fixture id is unseeded.
    @MainActor
    static func albumDetail(albumId: String) -> AlbumDetail {
        guard let album = albumDetails[albumId] else {
            fatalError("no preview album for id: \(albumId)")
        }
        return album.detail
    }

    /// The primary release's fat detail for a seeded shot album — tracks,
    /// groups, and duration, drawn from the same seed the album-detail tree
    /// reads. Used by the leaf shots that take a `ReleaseDetail` directly
    /// (track list, track row).
    @MainActor
    static func releaseDetail(albumId: String) -> ReleaseDetail {
        albumDetail(albumId: albumId).shownRelease
    }

    /// One `Track` for the `TrackRowView` shots. `displayArtist` non-nil
    /// exercises the compilation row (core sets it only for compilations).
    static func previewTrack(
        id: String = "t-preview",
        title: String = "Track Title",
        position: String = "1",
        durationMs: UInt64 = 214_000,
        displayArtist: String? = nil
    ) -> Track {
        Track(
            from: previewBridgeTrack(
                id: id,
                title: title,
                position: position,
                durationMs: durationMs,
                artist: displayArtist ?? "Artist Name",
                displayArtist: displayArtist
            )
        )
    }

    /// One `BridgeTrack`, by `artist` on its line.
    static func previewBridgeTrack(
        id: String,
        title: String,
        position: String,
        durationMs: UInt64,
        artist: String,
        displayArtist: String? = nil
    ) -> BridgeTrack {
        BridgeTrack(
            id: id,
            title: title,
            durationMs: durationMs,
            durationClock: BridgeDurationClock.length(ms: durationMs),
            artistLine: .named(artist),
            displayArtist: displayArtist.map(BridgeCreditLine.named),
            positionText: position,
            works: [],
            rating: .stars(mine: nil)
        )
    }

    /// A release in a chosen storage state, as the release's read gives it,
    /// for the storage band and storage-sheet shots: the storage status
    /// line, the pin flag and the actions core computes all vary by
    /// locality, so each state is its own fixture.
    static func storageBridgeRelease(
        storageState: BridgeReleaseStorageState,
        storageActions: [BridgeReleaseStorageAction],
        playability: BridgeReleasePlayability
    ) -> BridgeRelease {
        let files = previewReleaseFiles
        let facts = PreviewData.pressingFacts(
            country: "US",
            media: PreviewData.media(.cd)
        )
        let bridge = BridgeRelease(
            id: "rel-storage-preview",
            albumId: "a-storage-preview",
            name: .described(
                year: 2019,
                media: bridgeMediaTerms(media: PreviewData.media(.cd))
            ),
            editionTerms: bridgeEditionTerms(
                year: nil,
                labels: [
                    BridgeEditionLabel(
                        name: "Some Label",
                        catalogNumbers: ["CAT-0001"]
                    )
                ],
                area: facts.area
            ),
            facts: facts,
            mediaTerms: bridgeMediaTerms(media: facts.media),
            pressingDetails: bridgePressingDetails(facts: facts),
            storageState: storageState,
            storageActions: storageActions,
            upload: nil,
            transitioning: false,
            credits: [],
            sourceAudio: .uniform(
                descriptor: BridgeSourceAudioDescriptor(
                    layout: .file,
                    format: previewReleaseAudioFormat
                )
            ),
            otherFiles: [],
            hasOtherFiles: false,
            imageFiles: [previewReleaseCoverFile],
            galleryItems: [],
            galleryItemCount: 0,
            playability: playability,
            offersPlayback: playability == .playable,
            showsTransferLines: false,
            moveToThisDevice: nil,
            downloadStatus: nil,
            // Every catalog, so the expansion's facts-line popover shows
            // what a release a MusicBrainz pick linked all the way out
            // reads like.
            records: PreviewData.releaseRecordsEveryCatalog,
            hasRecords: true,
            totalDuration: .minutesOnly(minutes: 39),
            fileCount: Int64(files.count),
            totalSize: files.reduce(UInt64(0)) { $0 + $1.fileSize },
            cover: nil
        )
        return bridge
    }
}

// Fixture support for `AlbumDetailView`: answers the detail view's album
// read from the shot albums, and injects the services the view tree pulls
// from the environment.

extension PreviewData {
    /// A library whose album detail read answers each id with the shot
    /// album of that id, so `AlbumDetailView` runs its real read.
    static func albumDetailLibrary() -> Library {
        Library(
            releaseDetail: {
                .fixed(answers: UnansweredCount()) { id in
                    albumDetails.values.lazy.flatMap(\.releases)
                        .first { $0.id == id }
                }
            },
            albumPageReads: AlbumPageReads(
                albumHead: {
                    .fixed(answers: UnansweredCount()) { albumId in
                        albumDetails[albumId]?.head
                    }
                },
                albumReleaseChoices: {
                    .fixed(answers: UnansweredCount()) { request in
                        albumDetails[request.albumId]?
                            .showing(chosenReleaseId: request.chosenReleaseId)
                            .choices
                    }
                },
                albumRelease: {
                    .fixed(answers: UnansweredCount()) { request in
                        albumDetails[request.albumId]?
                            .showing(chosenReleaseId: request.chosenReleaseId)
                            .shownRelease
                    }
                },
                albumTrackList: {
                    .fixed(answers: UnansweredCount()) { request in
                        albumDetails[request.albumId]?
                            .showing(chosenReleaseId: request.chosenReleaseId)
                            .trackList
                    }
                }
            )
        )
    }

    /// Reads whose Storage sheet file table answers with the shot
    /// release's files.
    static func albumDetailStorageReads() -> StorageReads {
        StorageReads(releaseFiles: {
            .fixed(previewReleaseFiles, answers: UnansweredCount())
        })
    }

    static let previewReleaseAudioFormat = BridgeAudioFormat(
        codec: "FLAC",
        sampleRateHz: 44_100,
        bitsPerSample: 16,
        bitrateKbps: nil,
        channels: 2
    )

    static let previewReleaseCoverFile = BridgeFile(
        id: "f-cover",
        originalFilename: "cover.jpg",
        name: "cover.jpg",
        folder: nil,
        kind: .image(format: "JPEG"),
        fileSize: 2_450_000,
        contentType: "image/jpeg",
        isImage: true,
        audioFormat: nil
    )

    /// Audio + cover files for the storage sheet's file table.
    static let previewReleaseFiles: [BridgeFile] = [
        BridgeFile(
            id: "f-1",
            originalFilename: "01 - Track Title.flac",
            name: "01 - Track Title.flac",
            folder: nil,
            kind: .audio(format: "FLAC"),
            fileSize: 38_400_000,
            contentType: "Audio",
            isImage: false,
            audioFormat: previewReleaseAudioFormat
        ),
        BridgeFile(
            id: "f-2",
            originalFilename: "02 - Track Title.flac",
            name: "02 - Track Title.flac",
            folder: nil,
            kind: .audio(format: "FLAC"),
            fileSize: 41_100_000,
            contentType: "Audio",
            isImage: false,
            audioFormat: previewReleaseAudioFormat
        ),
        previewReleaseCoverFile,
    ]
}

extension View {
    /// Injects every service the `AlbumDetailView` tree reads from the
    /// environment so its real body — and the modal sheets it can present
    /// (images, the release editor, storage) — render without a
    /// missing-environment trap. The helper injects eight `.stub` domain
    /// services, a `Library` that returns the shot albums when the view
    /// reads an album, a projection store over another such library, the four services
    /// the modal sheets read (`Importer`, `ImportStore`, `OutboxStore`,
    /// `ConfigStore`), and a new `PlaybackStore` and `UiStore`. The helper rebuilds no part of
    /// the view.
    @MainActor
    func albumDetailPreviewEnvironment() -> some View {
        // Each call builds its own library over the same shot albums:
        // the missing-environment audit resolves a call's return type,
        // and no local binding inside an environment modifier.
        self
            .environment(ImageStore.stub())
            .environment(Playback.stub())
            .environment(Queue.stub())
            .environment(PreviewData.albumDetailLibrary())
            .environment(PreviewData.albumDetailStorageReads())
            .environment(AlbumDetailsReads())
            .environment(
                LibraryProjectionStore(
                    library: PreviewData.albumDetailLibrary()
                )
            )
            .environment(ReleaseEditor.stub())
            .environment(Sync.stub())
            .environment(Downloads.stub())
            .environment(TrackSave.stub())
            .environment(Outputs.stub())
            .environment(Importer.stub())
            .environment(PlaybackStore())
            .environment(UiStore())
            .environment(SettingsNavigation())
            .environment(\.openSettingsWindow, OpenSettingsWindowAction {})
            .environment(\.pointerOverLink, nil)
            .environment(ImportStore())
            .environment(OutboxStore(uploadsPaused: false))
            .environment(PreviewData.configStore())
    }
}
