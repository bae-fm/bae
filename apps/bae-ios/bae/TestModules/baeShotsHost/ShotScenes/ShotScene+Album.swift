@testable import BaeKitServices
@testable import BaeKitStore
import SwiftUI

@testable import BaeKit
@testable import IosLibrary
@testable import ShotsHarness

extension ShotScene {
    /// The album page (`ios.album.`) as each board draws it: opened from
    /// Albums, with the boards' track in the bar, its menu, dialogs and
    /// sheets opened by the taps that open them.
    static let albumScenes: [ShotScene] = [
        ShotScene(id: "ios.album.page") {
            albumPage(BoardAlbum.lowTideHours)
        },
        // The head half gone, wholly gone, and wholly gone under a title too
        // long for the bar: the bar's title at half and full strength.
        ShotScene(id: "ios.library.album.scrolled-half") {
            albumPage(BoardAlbum.lowTideHours, scrolledBy: 210)
        },
        ShotScene(id: "ios.library.album.scrolled") {
            albumPage(BoardAlbum.lowTideHours, scrolledBy: 420)
        },
        ShotScene(id: "ios.library.album.scrolled-long-name") {
            albumPage(
                BoardAlbum.longName,
                in: ShotLibrary(track: .onLongNameAlbum),
                scrolledBy: 420
            )
        },
        ShotScene(id: "ios.album.record-sides") {
            albumPage(BoardAlbum.lowTideHoursOnVinyl)
        },
        ShotScene(id: "ios.album.rating") {
            var detail = BoardAlbum.lowTideHours
            detail.rating = .stars(mine: .four, raters: nil)
            return albumPage(detail)
        },
        // The details boards are scrolled up to the details: the page scrolls
        // by `detailsScroll`, or as far as its content allows when that is
        // less.
        ShotScene(id: "ios.album.credits") {
            albumPage(BoardAlbum.lowTideHours, scrolledBy: 5000)
        },
        ShotScene(id: "ios.album.credits.none") {
            albumPage(
                BoardAlbum.lowTideHours,
                details: BoardDetails.releaseDetails(credits: false),
                scrolledBy: detailsScroll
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
        ShotScene(id: "ios.album.page.upload-queued") {
            albumPage(BoardAlbum.lowTideHours.uploading())
        },
        ShotScene(id: "ios.album.page.upload-missing-original") {
            albumPage(BoardAlbum.lowTideHours.uploading(missing: "01 Harbor Lights.flac"))
        },
        ShotScene(id: "ios.album.page.two-releases-pinning") {
            let shot = ShotLibrary()
            let detail = BoardAlbum.lowTideHours.pinning(.downloading).withReissue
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
            // The board plays Northbound, since Low Tide Hours is not on this
            // iPhone.
            albumPage(
                BoardAlbum.lowTideHours.changingRelease { release in
                    release.playability = .onOtherDevice(device: .active(name: "Ana’s Mac"))
                    release.offersPlayback = false
                },
                in: ShotLibrary(elapsed: 88, track: .northbound)
            )
        },
        ShotScene(id: "ios.album.menu", touches: "Album options") {
            albumPage(BoardAlbum.lowTideHours.pinned)
        },
        ShotScene(id: "ios.album.track-menu", touches: [.hold("5, Tin Roof, 5:41")]) {
            albumPage(BoardAlbum.lowTideHours)
        },
        ShotScene(id: "ios.album.rate", touches: ["Album options", "Rate"]) {
            var detail = BoardAlbum.lowTideHours.pinned
            detail.rating = .stars(
                mine: .four,
                raters: [.you, .member(name: "Ana", stars: .five)]
            )
            return albumPage(detail)
        },
        ShotScene(id: "ios.album.rating.heart", touches: "Album options") {
            var detail = BoardAlbum.lowTideHours.pinned
            detail.rating = .heart(hearted: true, hearters: [.you, .member(name: "Ana")])
            return albumPage(detail)
        },
        ShotScene(id: "ios.album.rating.none", touches: "Album options") {
            var detail = BoardAlbum.lowTideHours.pinned
            detail.rating = .hidden
            return albumPage(detail)
        },
        ShotScene(id: "ios.album.set-primary-release", touches: "Album options") {
            var detail = BoardAlbum.lowTideHours.pinned.withReissue
            detail.shownReleaseCanBecomePrimary = true
            return albumPage(detail)
        },
        ShotScene(id: "ios.album.delete", touches: ["Album options", "Delete album…"]) {
            albumPage(BoardAlbum.lowTideHours.pinned)
        },
        ShotScene(
            id: "ios.album.delete.failed",
            touches: ["Album options", "Delete album…", "Delete"]
        ) {
            albumPage(BoardAlbum.lowTideHours.pinned, deleteFailure: deleteFailure)
        },
        ShotScene(id: "ios.album.unpin", touches: ["Album options", "Unpin"]) {
            albumPage(BoardAlbum.lowTideHours.pinned)
        },
        ShotScene(id: "ios.album.on-another-device-sheet", touches: "Show where it is") {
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
        _ detail: BoardAlbumDetail,
        in shot: ShotLibrary = ShotLibrary(),
        deleteFailure: BridgeError? = nil,
        details: BridgeReleaseDetails = BoardDetails.releaseDetails(),
        scrolledBy: CGFloat? = nil,
        sheet: AnyView? = nil,
        readsAddTargets: Bool = false
    ) -> ShotStage {
        let head = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) { (albumId: String) in
                albumId == detail.album.id ? detail.head : nil
            }
        )
        let choices = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (request: BridgeAlbumDetailRequest) in
                request.albumId == detail.album.id ? detail.choices : nil
            }
        )
        let marked = detail.trackList(playing: shot.playingTrackId)
        let trackList = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (request: BridgeAlbumDetailRequest) in
                request.albumId == detail.album.id ? marked : nil
            }
        )
        let release = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (request: BridgeAlbumDetailRequest) in
                request.albumId == detail.album.id ? detail.shownRelease : nil
            }
        )
        let canCreate = shot.awaited(PulledValues.fixed(true))
        let sheetAnswers = UnansweredCount()
        let addTargets = PulledValues.fixed(BoardPlaylists.addTargets)
        let targets = readsAddTargets ? FirstAnswer(sheetAnswers).counting(addTargets) : addTargets
        shot.library = Library(
            playlistReads: PlaylistReads(
                playlistAddTargets: { targets },
                canCreatePlaylist: { canCreate }
            ),
            albumPageReads: AlbumPageReads(
                albumHead: { head },
                albumReleaseChoices: { choices },
                albumRelease: { release },
                albumTrackList: { trackList }
            ),
            albumWrites: AlbumWrites(
                deleteAlbum: { _ in
                    if let deleteFailure { throw deleteFailure }
                }
            )
        )
        shot.albumDetailsReads = albumDetailsReads(shot, of: detail, details: details)
        shot.storageReads = storageReads(shot, detail: detail)
        shot.playing()
        let page = AlbumPageContainer(albumId: detail.album.id, back: Text("Albums"))
        if let scrolledBy {
            return shot.stage(page, isDrawn: { $0.pageScrolled(by: scrolledBy) })
        }
        guard let sheet else { return shot.stage(page) }
        return shot.stage(
            page.modifier(AlbumShotSheet(sheet: sheet, pageAnswers: shot.answers)),
            isReady: { sheetAnswers.value == 0 },
            isDrawn: { $0.windowPresentsSheets(1) }
        )
    }

    /// The storage of `detail`'s shown release, as the page's read answers it.
    private static func storageReads(
        _ shot: ShotLibrary,
        detail: BoardAlbumDetail
    ) -> StorageReads {
        // The page asks for the storage as it shows, so the shot waits for it.
        let storage = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == detail.shownRelease.id ? detail.storage : nil
            }
        )
        return StorageReads(releaseStorageBand: { storage })
    }

    /// How far the details board scrolls the album page up, so the release's
    /// links end above the player bar as the board draws them.
    private static var detailsScroll: CGFloat { 383 }

    /// `details` for the release the page shows and the boards' Credits of
    /// Low Tide Hours' fourth track, as the reads of the album page answer
    /// them.
    private static func albumDetailsReads(
        _ shot: ShotLibrary,
        of detail: BoardAlbumDetail,
        details: BridgeReleaseDetails
    ) -> AlbumDetailsReads {
        // The page asks for the details as it shows, so the shot waits for
        // them. It asks for Credits only when a scene taps it.
        let release = shot.awaited(
            KeyedDetailQuery.fixed(answers: shot.answers) {
                (id: String) in
                id == detail.shownRelease.id ? details : nil
            }
        )
        let track = KeyedDetailQuery.fixed(answers: shot.answers) {
            (id: String) in
            id == BoardAlbum.playingTrackId ? BoardDetails.trackCredits() : nil
        }
        return AlbumDetailsReads(releaseDetails: { release }, trackCredits: { track })
    }
}

/// Let the album's accessibility tree reach the lazy Details view before
/// the sheet takes accessibility focus. The Details view starts its read
/// when SwiftUI creates it.
private struct AlbumShotSheet: ViewModifier {
    let sheet: AnyView
    let pageAnswers: UnansweredCount
    @State
    private var showing = false

    func body(content: Content) -> some View {
        content
            .sheet(isPresented: $showing) { sheet }
            .onChange(of: pageAnswers.value, initial: true) { _, outstanding in
                if outstanding == 0 { showing = true }
            }
    }
}

extension BoardAlbumDetail {
    /// The album with a second release, its shown release named "CD", as the
    /// header's pop-up of releases shows them.
    fileprivate var withReissue: BoardAlbumDetail {
        var detail = self
        var reissue = detail.shownRelease
        reissue.id = BoardLibrary.id("Low Tide Hours reissue")
        reissue.name = .named(name: "LP · 2014 reissue")
        detail.shownRelease.name = .named(name: "CD")
        detail.releases = [detail.shownRelease, reissue]
        detail.showsReleaseChoices = true
        return detail
    }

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
        var detail = self
        detail.storage.storageActions = [.unpin]
        return detail
    }

    /// The album with its shown release's upload queued, or held by the
    /// missing original `missing`, which the page shows above its tracks.
    fileprivate func uploading(missing: String? = nil) -> Self {
        var detail = self
        detail.storage.upload = BridgeReleaseUpload(
            progress: BridgeUploadProgress(queued: 1, uploading: 0, activity: .queued),
            summary: [],
            missing: missing
        )
        detail.storage.showsTransferLines = true
        return detail
    }

    /// The album with a pin of its shown release `status`, which the page
    /// shows above its tracks.
    fileprivate func pinning(_ status: BridgeReleaseDownloadStatus) -> Self {
        var detail = self
        detail.storage.downloadStatus = status
        detail.storage.showsTransferLines = true
        return detail
    }
}

extension UIView {
    /// Whether the page's scroll view, once its content is tall enough, has
    /// scrolled `points` down, or as far as its content and the room it keeps
    /// above the mini player allow when that is less: a call that finds it
    /// not there scrolls it and answers no, so the next call draws.
    fileprivate func pageScrolled(by points: CGFloat) -> Bool {
        guard let scroll = tallestScrollView(),
            scroll.contentSize.height > scroll.bounds.height
        else { return false }
        let furthest =
            scroll.contentSize.height - scroll.bounds.height + scroll.adjustedContentInset.bottom
        let target = min(points, furthest)
        guard scroll.contentOffset.y == target else {
            scroll.setContentOffset(CGPoint(x: 0, y: target), animated: false)
            return false
        }
        return true
    }

    private func tallestScrollView() -> UIScrollView? {
        let inner = subviews.compactMap { $0.tallestScrollView() }
        let all = (self as? UIScrollView).map { [$0] + inner } ?? inner
        return all.max { $0.contentSize.height < $1.contentSize.height }
    }
}
