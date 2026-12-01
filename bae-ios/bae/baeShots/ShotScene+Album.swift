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
            detailsPage(BoardDetails.releaseDetails())
        },
        ShotScene(id: "ios.album.credits.none") {
            detailsPage(BoardDetails.releaseDetails(credits: false))
        },
        ShotScene(id: "ios.album.track-credits", taps: ["Options for Low Tide Hours", "Credits"]) {
            albumPage(BoardAlbum.lowTideHours)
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
                    release.playability = .onOtherDevice(device: .active(name: "Ana’s Mac"))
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
                    release.playability = .onOtherDevice(device: .active(name: "Ana’s Mac"))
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
                    category: .databaseBusy,
                    detail: "the picture's tiles could not be read"
                )
            })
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
            albumWrites: AlbumWrites(
                deleteAlbum: { _ in
                    if let deleteFailure { throw deleteFailure }
                }
            )
        )
        shot.albumDetailsReads = albumDetailsReads(shot)
        shot.playing()
        return shot.stage(AlbumPageContainer(albumId: detail.album.id, back: Text("Albums")))
    }

    /// The boards' Details of Low Tide Hours and Credits of its fourth
    /// track, as the reads of the album page answer them.
    private static func albumDetailsReads(_ shot: ShotLibrary) -> AlbumDetailsReads {
        // Neither read is awaited: the page asks for them only when a scene
        // taps Details or Credits, and the query counts its request then.
        let release = KeyedDetailQuery.fixed(answers: shot.answers) {
            (id: String) in
            id == BoardAlbum.lowTideHours.shownRelease.id ? BoardDetails.releaseDetails() : nil
        }
        let track = KeyedDetailQuery.fixed(answers: shot.answers) {
            (id: String) in
            id == BoardAlbum.playingTrackId ? BoardDetails.trackCredits() : nil
        }
        return AlbumDetailsReads(releaseDetails: { release }, trackCredits: { track })
    }

    /// The Details page of the album, as opened from its page, over the
    /// reads that answer with `details`.
    private static func detailsPage(_ details: BridgeReleaseDetails) -> ShotStage {
        let shot = ShotLibrary()
        let read = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == details.releaseId ? details : nil
            }
        )
        shot.albumDetailsReads = AlbumDetailsReads(releaseDetails: { read })
        shot.playing()
        return shot.stage(
            ReleaseDetailsContainer(releaseId: details.releaseId)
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
