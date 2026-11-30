import SwiftUI

@testable import BaeKit
@testable import baeViews

extension ShotScene {
    /// The album page (`ios.album.`) as each board draws it: opened from
    /// Albums, with the boards' track in the bar, its menu, dialogs and
    /// sheets opened by the taps that open them; and its gallery.
    static let albumScenes: [ShotScene] = [
        ShotScene(id: "ios.album.page") {
            albumPage(BoardAlbum.lowTideHours)
        },
        ShotScene(id: "ios.album.record-sides") {
            albumPage(BoardAlbum.lowTideHoursOnVinyl)
        },
        ShotScene(id: "ios.album.rating") {
            var detail = BoardAlbum.lowTideHours
            detail.rating = .stars(mine: .four, raters: nil)
            return albumPage(detail)
        },
        ShotScene(id: "ios.album.credits") {
            albumPage(
                BoardAlbum.lowTideHours.changingRelease { release in
                    release.credits = [
                        credit("Producer", "Ines Varga"),
                        credit("Engineer", "Pell Marsh"),
                        credit("Arranger", "Ada Lindqvist"),
                    ]
                    release.hasCredits = true
                    release.sourceAudio = .uniform(
                        descriptor: BridgeSourceAudioDescriptor(
                            layout: .file,
                            format: BridgeAudioFormat(
                                codec: "FLAC",
                                sampleRateHz: 44_100,
                                bitsPerSample: 16,
                                bitrateKbps: nil,
                                channels: 2
                            )
                        )
                    )
                }
            )
        },
        ShotScene(id: "ios.album.links-and-files") {
            albumPage(
                BoardAlbum.lowTideHours.changingRelease { release in
                    release.records = [
                        BridgeReleaseRecord(
                            catalog: .musicBrainz,
                            url: catalogPage("https://musicbrainz.org/release/1")
                        ),
                        BridgeReleaseRecord(
                            catalog: .discogs,
                            url: catalogPage("https://www.discogs.com/release/1")
                        ),
                        BridgeReleaseRecord(
                            catalog: .wikidata,
                            url: catalogPage("https://www.wikidata.org/wiki/Q1")
                        ),
                    ]
                    release.hasRecords = true
                    release.otherFiles = [
                        file("Low Tide Hours.cue", kind: .cueSheet),
                        file("Low Tide Hours.log", kind: .ripLog),
                        file("booklet.pdf", kind: .pdf),
                    ]
                    release.hasOtherFiles = true
                }
            )
        },
        ShotScene(id: "ios.album.page.pin-queued") {
            albumPage(BoardAlbum.lowTideHours.pinning(.queued))
        },
        ShotScene(id: "ios.album.page.pin-failed") {
            albumPage(
                BoardAlbum.lowTideHours.pinning(.failed(error: "The cloud did not answer."))
            )
        },
        ShotScene(id: "ios.album.page.two-releases-pinning") {
            let shot = ShotLibrary()
            var detail = BoardAlbum.lowTideHours.pinning(.downloading)
            var reissue = detail.shownRelease
            reissue.id = BoardLibrary.id("Low Tide Hours reissue")
            reissue.name = .named(name: "LP · 2014 reissue")
            detail.shownRelease.name = .named(name: "CD")
            detail.releases = [detail.shownRelease, reissue]
            detail.showsReleaseChoices = true
            shot.downloadStore = DownloadStore(
                releaseProgress: .downloads(
                    holding: [
                        detail.shownRelease.id: BridgeDownloadTransferProgress(
                            bytesDone: 120_000_000,
                            bytesTotal: 300_000_000,
                            fraction: 0.4,
                            throughputBps: 0
                        )
                    ]
                )
            )
            return albumPage(detail, in: shot)
        },
        ShotScene(id: "ios.album.page.on-another-device") {
            albumPage(
                BoardAlbum.lowTideHours.changingRelease { release in
                    release.playability = .onOtherDevice(device: .active(name: "Ana's Mac"))
                    release.offersPlayback = false
                }
            )
        },
        ShotScene(id: "ios.album.menu", taps: "Album options") {
            albumPage(BoardAlbum.lowTideHours.pinned)
        },
        ShotScene(id: "ios.album.rate", taps: ["Album options", "Rate"]) {
            var detail = BoardAlbum.lowTideHours.pinned
            detail.rating = .stars(
                mine: .four,
                raters: [.you, .person(name: "Ana", stars: .five)]
            )
            return albumPage(detail)
        },
        ShotScene(id: "ios.album.rating.heart", taps: "Album options") {
            var detail = BoardAlbum.lowTideHours.pinned
            detail.rating = .heart(hearted: true, hearters: [.you, .person(name: "Ana")])
            return albumPage(detail)
        },
        ShotScene(id: "ios.album.rating.none", taps: "Album options") {
            var detail = BoardAlbum.lowTideHours.pinned
            detail.rating = .hidden
            return albumPage(detail)
        },
        ShotScene(id: "ios.album.set-primary-release", taps: "Album options") {
            var detail = BoardAlbum.lowTideHours.pinned
            detail.shownReleaseCanBecomePrimary = true
            return albumPage(detail)
        },
        ShotScene(id: "ios.album.delete", taps: ["Album options", "Delete album…"]) {
            albumPage(BoardAlbum.lowTideHours.pinned)
        },
        ShotScene(
            id: "ios.album.delete.failed",
            taps: ["Album options", "Delete album…", "Delete"]
        ) {
            albumPage(BoardAlbum.lowTideHours.pinned, deleteFailure: deleteFailure)
        },
        ShotScene(id: "ios.album.unpin", taps: ["Album options", "Unpin"]) {
            albumPage(BoardAlbum.lowTideHours.pinned)
        },
        ShotScene(id: "ios.album.on-another-device-sheet", taps: "Show where it is") {
            albumPage(
                BoardAlbum.lowTideHours.changingRelease { release in
                    release.playability = .onOtherDevice(device: .active(name: "Ana's Mac"))
                    release.offersPlayback = false
                }
            )
        },
        ShotScene(id: "ios.album.gallery") {
            let shot = ShotLibrary()
            let release = BoardAlbum.lowTideHours.shownRelease
            return shot.stage(
                GalleryContainer(
                    releaseId: release.id,
                    title: "Low Tide Hours",
                    items: [
                        BridgeGalleryItem(
                            id: BoardLibrary.id("Low Tide Hours cover.jpg"),
                            label: .file(name: "cover.jpg"),
                            source: .cover(image: BoardArtwork.ref("Low Tide Hours"))
                        )
                    ],
                    count: 4
                )
            )
        },
        ShotScene(id: "ios.album.gallery.loading") {
            // The picture never arrives, so the gallery keeps its wait.
            galleryStage(
                waitsForPicture: false,
                releaseImage: { _, _, _ in
                    try await Task.sleep(for: .seconds(3600))
                    throw CancellationError()
                }
            )
        },
        ShotScene(id: "ios.album.gallery.zoom-failed") {
            galleryStage(releaseImage: { _, _, _ in
                throw BridgeError.Diagnostic(
                    category: .database,
                    detail: "the picture's tiles could not be read"
                )
            })
        },
        component("ios.album.page.every-storage-state") {
            everyStorageState
        },
    ]

    /// The gallery of the album's cover, whose pictures `releaseImage`
    /// answers; a scene that shows the wait does not wait for the picture.
    private static func galleryStage(
        waitsForPicture: Bool = true,
        releaseImage: @escaping @Sendable (String, BridgeGallerySource, UInt32) async throws -> Data
    ) -> ShotStage {
        let images = ImageStore(
            fetchLibraryImageBytes: { image, _ in try BoardArtwork.data(named: image.id) },
            fetchReleaseImageBytes: releaseImage
        )
        let release = BoardAlbum.lowTideHours.shownRelease
        return ShotLibrary()
            .stage(
                GalleryContainer(
                    releaseId: release.id,
                    title: "Low Tide Hours",
                    items: [
                        BridgeGalleryItem(
                            id: BoardLibrary.id("Low Tide Hours cover.jpg"),
                            label: .file(name: "cover.jpg"),
                            source: .cover(image: BoardArtwork.ref("Low Tide Hours"))
                        )
                    ],
                    count: 4
                )
                .environment(images),
                isReady: { !waitsForPicture || images.unansweredImages == 0 }
            )
    }

    /// Every pin and upload state the board lists under its headings, each
    /// under the words that name it.
    @ViewBuilder
    private static var everyStorageState: some View {
        VStack(alignment: .leading, spacing: 0) {
            IosListHeading(Text("Pin"))
            stateCaption("Queued to pin")
            IosPinControl(.queued) {}
            stateCaption("Pinning")
            IosPinControl(.downloading(progress: pinProgress.source(for: "rel-pin"))) {}
            stateCaption("Could not pin")
            IosPinControl(.failed(details: {}, retry: {})) {}
            IosListHeading(Text("Upload"))
            stateCaption("Queued to upload")
            IosUploadLine(phase: "Queued to upload", missing: nil)
            stateCaption("Held by a missing original")
            IosUploadLine(phase: "Queued to upload", missing: "01 Harbor Lights.flac")
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private static var pinProgress: LatestStream<BridgeDownloadTransferProgress> {
        .downloads(
            holding: [
                "rel-pin": BridgeDownloadTransferProgress(
                    bytesDone: 120_000_000,
                    bytesTotal: 300_000_000,
                    fraction: 0.4,
                    throughputBps: 0
                )
            ]
        )
    }

    private static func stateCaption(_ words: String) -> some View {
        Text(verbatim: words)
            .themeText(.detail)
            .foregroundStyle(Theme.textSecondary)
            .padding(.horizontal, ThemeSpace.edge)
            .padding(.bottom, ThemeSpace.compact)
    }

    /// Why the board's delete fails, behind its notice's Details.
    private static var deleteFailure: BridgeError {
        BridgeError.Diagnostic(category: .database, detail: "the album's rows are locked")
    }

    /// `detail`'s page, opened from Albums, its fourth track playing, with
    /// the boards' playlists for a track's Add to playlist….
    static func albumPage(
        _ detail: BridgeAlbumDetail,
        in shot: ShotLibrary = ShotLibrary(),
        deleteFailure: BridgeError? = nil
    ) -> ShotStage {
        let album = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (request: BridgeAlbumDetailRequest) in
                request.albumId == detail.album.id ? detail : nil
            }
        )
        let playlists = shot.awaited(PulledValues.fixed(BoardPlaylists.listing))
        shot.library = Library(
            albumDetail: { album },
            playlists: { playlists },
            deleteAlbum: { _ in
                if let deleteFailure { throw deleteFailure }
            }
        )
        shot.playing()
        return shot.stage(AlbumPageContainer(albumId: detail.album.id, back: Text("Albums")))
    }

    private static func credit(_ role: String, _ name: String) -> BridgeCreditRow {
        BridgeCreditRow(
            role: BridgeCreditRole(role: .verbatim(text: role), qualifiers: []),
            artists: .named(name),
            tracks: []
        )
    }

    private static func file(_ name: String, kind: BridgeFileKind) -> BridgeFile {
        BridgeFile(
            id: BoardLibrary.id(name),
            originalFilename: name,
            name: name,
            folder: nil,
            kind: kind,
            fileSize: 4_000,
            contentType: "application/octet-stream",
            isImage: false,
            audioFormat: nil
        )
    }
}

extension BridgeAlbumDetail {
    /// The album with `change` made to the release its page shows.
    fileprivate func changingRelease(_ change: (inout BridgeRelease) -> Void) -> Self {
        var detail = self
        change(&detail.shownRelease)
        detail.releases = [detail.shownRelease]
        return detail
    }

    /// The album with its shown release pinned on this iPhone, which its
    /// menu offers to unpin.
    fileprivate var pinned: Self {
        changingRelease { release in
            release.storageActions = [.unpin]
        }
    }

    /// The album with a pin of its shown release `status`, which the page
    /// shows above its tracks.
    fileprivate func pinning(_ status: BridgeReleaseDownloadStatus) -> Self {
        changingRelease { release in
            release.downloadStatus = status
            release.showsTransferLines = true
        }
    }
}
