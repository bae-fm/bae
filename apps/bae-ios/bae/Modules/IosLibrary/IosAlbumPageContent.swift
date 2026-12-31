import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import IosComponents
import IosServices
import SwiftUI

/// The album page below its bar, for the release it shows: its head with
/// Play and, for an album of several releases, the pop-up of its releases,
/// then the transfer lines, the tracks under each side's or disc's heading
/// and the release's details under the last track. The cover opens the
/// release's images, and a release only another device holds names the device
/// in a sheet. A page opened at a track scrolls to it.
struct IosAlbumPageContent<Notice: View>: View {
    @CountsBody(IosAlbumPageContent.self)
    private var countsBody

    let detail: AlbumPageValue
    /// A heart the person chose, which the head shows in place of the read's
    /// until its write returns.
    let pendingHeart: PendingHeart
    /// The shown release's storage, which the transfer lines follow.
    let storage: DetailReadState<BridgeReleaseStorageBand>
    /// Tells the bar's title how tall the head is.
    let scroll: IosPageScroll
    /// Read the storage again after its read failed.
    let retryStorage: () -> Void
    /// Show the release `releaseId` names.
    let onPickRelease: (_ releaseId: String) -> Void
    /// The track the page scrolls to, when a track opened it.
    let focus: String?
    /// What a track's menu opens.
    let opener: TrackMenuOpener
    /// What shows over the head, such as why a delete failed. It scrolls
    /// away with the head.
    let notice: Notice

    @Environment(SessionMessages.self)
    private var messages
    @Environment(BugReports.self)
    private var bugReports
    @State
    private var showsGallery = false
    @State
    private var showsWhere = false

    init(
        detail: AlbumPageValue,
        pendingHeart: PendingHeart,
        storage: DetailReadState<BridgeReleaseStorageBand>,
        scroll: IosPageScroll,
        retryStorage: @escaping () -> Void,
        onPickRelease: @escaping (_ releaseId: String) -> Void,
        focus: String?,
        opener: TrackMenuOpener,
        @ViewBuilder notice: () -> Notice
    ) {
        self.detail = detail
        self.pendingHeart = pendingHeart
        self.storage = storage
        self.scroll = scroll
        self.retryStorage = retryStorage
        self.onPickRelease = onPickRelease
        self.focus = focus
        self.opener = opener
        self.notice = notice()
    }

    var body: some View {
        let shown = detail.release
        let release = ReleaseDetail(bridge: shown, reportingTo: bugReports)
        let album = detail.head.album
        ScrollViewReader { reader in
            LazyVStack(alignment: .leading, spacing: 0) {
                VStack(spacing: 0) {
                    notice
                    AlbumPageHead(
                        detail: detail,
                        pendingHeart: pendingHeart,
                        onPickRelease: onPickRelease,
                        onCover: shown.cover == nil ? nil : { @MainActor in showsGallery = true },
                        unplayable: release.unplayableLine == nil
                            ? nil : { @MainActor in showsWhere = true }
                    )
                }
                .iosPageHeader(scroll)
                switch storage {
                case .read(let storage) where storage.showsTransferLines:
                    ReleaseTransferLines(releaseId: shown.id, storage: storage)
                case .failed(let error):
                    IosNotice(
                        Text(verbatim: error.line),
                        tone: .danger,
                        primary: error.offersRetry
                            ? IosNoticeButton(label: Text("Retry"), action: retryStorage) : nil,
                        secondary: IosNoticeButton(label: Text("Details")) {
                            messages.show(error)
                        }
                    )
                    .padding(.top, ThemeSpace.related)
                    .padding(.horizontal, ThemeSpace.edge)
                case .reading, .missing, .read:
                    EmptyView()
                }
                ForEach(Array(detail.trackList.trackGroups.enumerated()), id: \.offset) {
                    _,
                    bridgeGroup in
                    let group = TrackGroup(from: bridgeGroup)
                    if let heading = group.heading {
                        IosListHeading(Text(verbatim: heading.text))
                    }
                    ForEach(group.tracks) { track in
                        AlbumTrackRow(
                            track: track,
                            albumId: album.id,
                            releaseId: shown.id,
                            opener: opener
                        )
                        .equatable()
                    }
                }
                AlbumReleaseDetailsContainer(releaseId: shown.id).equatable()
            }
            .onAppear {
                if let focus { reader.scrollTo(focus, anchor: .center) }
            }
        }
        .environmentSheet(
            item: Binding(
                get: {
                    showsWhere ? release.unplayableLine.map(IosAlbumOnAnotherDeviceSheet.init) : nil
                },
                set: { showsWhere = $0 != nil }
            )
        ) { $0 }
        .environmentCover(
            isPresented: Binding(
                get: { showsGallery && shown.cover != nil },
                set: { showsGallery = $0 }
            )
        ) {
            IosAlbumLightbox(releaseId: shown.id)
        }
        .countsLayout(countsBody)
    }
}

/// The album page's head: the album's cover, title, artist, year and rating,
/// the pop-up of its releases and Play. It reads the heart the person chose
/// itself, so a choice redraws the head and not the page around it, and
/// hands its face what the head shows, so a read's answer that leaves the
/// head as it was, such as the storage read's, redraws nothing.
private struct AlbumPageHead: View {
    @CountsBody(AlbumPageHead.self)
    private var countsBody

    let detail: AlbumPageValue
    let pendingHeart: PendingHeart
    let onPickRelease: (_ releaseId: String) -> Void
    let onCover: (@MainActor () -> Void)?
    let unplayable: (@MainActor () -> Void)?

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        AlbumPageHeadFace(
            album: detail.head.album,
            releaseId: detail.release.id,
            cover: detail.release.cover.map(ImageContent.libraryImage),
            choices: detail.choices,
            rating: pendingHeart.shown(detail.head.rating),
            onPickRelease: onPickRelease,
            onCover: onCover,
            unplayable: unplayable
        )
    }
}

/// The album page's head as it shows the album, the release and the heart
/// the album shows.
private struct AlbumPageHeadFace: View, Equatable {
    @CountsBody(AlbumPageHeadFace.self)
    private var countsBody

    let album: BridgeAlbum
    let releaseId: String
    let cover: ImageContent?
    let choices: BridgeAlbumReleaseChoices
    let rating: BridgeAlbumRating
    let onPickRelease: (_ releaseId: String) -> Void
    let onCover: (@MainActor () -> Void)?
    let unplayable: (@MainActor () -> Void)?

    @Environment(BugReports.self)
    private var bugReports

    /// Whether the face shows what `other` shows. Its actions act on the
    /// release it shows through the page's state, which stays while the page
    /// shows the album, so two faces of the same values act alike.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.album == rhs.album && lhs.releaseId == rhs.releaseId && lhs.cover == rhs.cover
            && lhs.choices == rhs.choices && lhs.rating == rhs.rating
            && (lhs.onCover == nil) == (rhs.onCover == nil)
            && (lhs.unplayable == nil) == (rhs.unplayable == nil)
    }

    var body: some View {
        let choices = choices
        let releaseId = releaseId
        IosAlbumHeader(
            title: album.title,
            artist: album.artistLine.text,
            year: album.year.map { PressingText.year($0) },
            rating: rating,
            cover: cover,
            releases: choices.showsReleaseChoices
                ? IosReleasePicker(
                    names: choices.releases.map { $0.displayName(reportingTo: bugReports) },
                    shown: Int(choices.shownReleaseIndex),
                    pick: { onPickRelease(choices.releases[$0].id) }
                ) : nil,
            onCover: onCover,
            unplayable: unplayable
        ) {
            AlbumPlayButton(releaseId: releaseId)
        }
        .countsLayout(countsBody)
    }
}

/// The album head's Play, which plays the shown release from its first
/// track. It takes only the release's id, so a change of the heart or the
/// cover around it leaves it as it was.
private struct AlbumPlayButton: View {
    @CountsBody(AlbumPlayButton.self)
    private var countsBody

    let releaseId: String

    @Environment(Playback.self)
    private var playback

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        IosButton(Text("Play"), large: true) {
            playback.playRelease(releaseId, nil, false)
        }
    }
}

/// Where a release only another device holds is: a sheet titled "Not on
/// this device" with Done, and core's words for the device ("Only on Ana's
/// Mac").
private struct IosAlbumOnAnotherDeviceSheet: View, Identifiable {
    @CountsBody(IosAlbumOnAnotherDeviceSheet.self)
    private var countsBody

    let line: String

    nonisolated var id: String { line }

    /// The sheet's height, as the board draws it.
    private static var height: CGFloat { 437 }

    var body: some View {
        IosSheet(
            Text("Not on this device"),
            end: .done,
            height: IosSheetHeight(points: Self.height)
        ) {
            IosNote(Text(verbatim: line))
        }
        .countsLayout(countsBody)
    }
}

/// One track of the album page: its number, title, the artist when it
/// differs from the album's, and its length. A tap plays the release from
/// the track, or pauses or resumes it while it is the track playing, and the
/// row reads what plays itself, so a play, pause or track change redraws
/// only the rows it changes.
private struct AlbumTrackRow: View, Equatable {
    @CountsBody(AlbumTrackRow.self)
    private var countsBody

    let track: Track
    let albumId: String
    let releaseId: String
    let opener: TrackMenuOpener
    /// Whether the row's menu offers Add to playlist, which is all of the
    /// opener that the equality reads.
    private let offersAddToPlaylist: Bool

    @Environment(Playback.self)
    private var playback
    @Environment(PlaybackStore.self)
    private var playbackStore

    init(track: Track, albumId: String, releaseId: String, opener: TrackMenuOpener) {
        self.track = track
        self.albumId = albumId
        self.releaseId = releaseId
        self.opener = opener
        offersAddToPlaylist = opener.addToPlaylist != nil
    }

    /// Whether the row shows what `other` shows. The row's menu and tap act
    /// on its track through the page's services, which stay while the page
    /// shows the release, so two rows of the same values act alike, and
    /// SwiftUI can skip the body of a row whose values stay when the page runs
    /// its own.
    nonisolated static func == (lhs: Self, rhs: Self) -> Bool {
        lhs.track == rhs.track && lhs.albumId == rhs.albumId && lhs.releaseId == rhs.releaseId
            && lhs.offersAddToPlaylist == rhs.offersAddToPlaylist
    }

    var body: some View {
        TrackRow(
            track: TrackMenuTrack(trackId: track.id, releaseId: releaseId, albumId: albumId),
            opener: opener,
            lead: .position(track.positionText),
            cover: .none,
            title: track.title,
            line: track.displayArtist?.text,
            duration: track.durationLabel,
            current: track.current,
            onAlbumPage: true,
            tap: .plays {
                if track.current != nil {
                    playback.playPause(for: playbackStore.nowPlaying)
                }
                else {
                    playback.playRelease(releaseId, track.id, false)
                }
            }
        )
        .countsLayout(countsBody)
    }
}
