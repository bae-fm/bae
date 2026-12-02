import SwiftUI

@testable import BaeKit
@testable import baeViews

extension ShotScene {
    /// The album page (`ios.album.`) as each board draws it: opened from
    /// Albums, with the boards' track in the bar, its menu, dialogs and
    /// sheets opened by the taps that open them.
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
        // The boards draw the page scrolled to its details, as a page opened
        // at its last track is.
        ShotScene(id: "ios.album.credits") {
            albumPage(BoardAlbum.lowTideHours, focus: lastTrackFocus)
        },
        ShotScene(id: "ios.album.credits.none") {
            albumPage(
                BoardAlbum.lowTideHours,
                details: BoardDetails.releaseDetails(credits: false),
                focus: lastTrackFocus
            )
        },
        // Credits opens from a track's long-press menu, which a shot cannot
        // open, so the scene shows the sheet as that menu's Credits opens it.
        ShotScene(id: "ios.album.track-credits") {
            albumPage(
                BoardAlbum.lowTideHours,
                sheet: AnyView(TrackCreditsContainer(trackId: BoardAlbum.playingTrackId))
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
    ]

    /// Why the board's delete fails, behind its notice's Details.
    private static var deleteFailure: BridgeError {
        BridgeError.Diagnostic(category: .database, detail: "the album's rows are locked")
    }

    /// `detail`'s page, opened from Albums, its fourth track playing, with
    /// the boards' playlists for a track's Add to playlist….
    static func albumPage(
        _ detail: BridgeAlbumDetail,
        in shot: ShotLibrary = ShotLibrary(),
        deleteFailure: BridgeError? = nil,
        details: BridgeReleaseDetails = BoardDetails.releaseDetails(),
        focus: AlbumTrackFocus? = nil,
        sheet: AnyView? = nil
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
        shot.albumDetailsReads = albumDetailsReads(shot, details: details)
        shot.playing()
        let page = AlbumPageContainer(albumId: detail.album.id, back: Text("Albums"), focus: focus)
        guard let sheet else { return shot.stage(page) }
        return shot.stage(
            page.sheet(isPresented: .constant(true)) { sheet },
            isDrawn: { $0.windowPresentsSheets(1) }
        )
    }

    /// The page of the album opened at its last track.
    private static var lastTrackFocus: AlbumTrackFocus {
        AlbumTrackFocus(
            releaseId: BoardAlbum.lowTideHours.shownRelease.id,
            trackId: BoardAlbum.lastTrackId
        )
    }

    /// `details` for Low Tide Hours and the boards' Credits of its fourth
    /// track, as the reads of the album page answer them.
    private static func albumDetailsReads(
        _ shot: ShotLibrary,
        details: BridgeReleaseDetails
    ) -> AlbumDetailsReads {
        // The page asks for the details as it shows, so the shot waits for
        // them. It asks for Credits only when a scene taps it.
        let release = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == BoardAlbum.lowTideHours.shownRelease.id ? details : nil
            }
        )
        let track = KeyedDetailQuery.fixed(answers: shot.answers) {
            (id: String) in
            id == BoardAlbum.playingTrackId ? BoardDetails.trackCredits() : nil
        }
        return AlbumDetailsReads(releaseDetails: { release }, trackCredits: { track })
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
