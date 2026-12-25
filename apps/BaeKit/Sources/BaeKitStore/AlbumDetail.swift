import BaeKit
import Foundation

/// What an album page's four reads last returned together, each as the bridge
/// gave it: the album's head, the choices among its releases, the shown
/// release and the shown release's tracks.
public struct AlbumPageValue: Sendable, Equatable {
    public let head: BridgeAlbumHead
    public let choices: BridgeAlbumReleaseChoices
    public let release: BridgeRelease
    public let trackList: BridgeAlbumTrackList

    public init(
        head: BridgeAlbumHead,
        choices: BridgeAlbumReleaseChoices,
        release: BridgeRelease,
        trackList: BridgeAlbumTrackList
    ) {
        self.head = head
        self.choices = choices
        self.release = release
        self.trackList = trackList
    }

    // periphery:ignore - iOS reads it, which the Mac's scan does not see.
    /// The shown release's tracks in playing order.
    public var tracks: [BridgeTrack] {
        trackList.trackGroups.flatMap(\.tracks)
    }
}

/// One album page as its four reads last returned them, in the words the
/// Mac page draws: the album, the choices among its releases, the shown
/// release and its tracks. Core reads no album page without a release.
public struct AlbumDetail: Sendable {
    public let album: BridgeAlbum
    /// How the page shows the album's ratings, and who gave them.
    public let rating: BridgeAlbumRating
    /// The album's releases in album order, the primary release first.
    public let releases: [BridgeReleaseChoice]
    /// The release the page shows: the one that holds the track its request
    /// named, else the one its request chose while the album holds it, else
    /// the primary release.
    public let shownRelease: ReleaseDetail
    /// The shown release's place in `releases`, which the release picker
    /// marks.
    public let shownReleaseIndex: Int
    /// Whether the shown release is not the primary release, so the page
    /// offers Set as primary release.
    public let shownReleaseCanBecomePrimary: Bool
    /// Whether the album has more than one release, so its page offers a
    /// choice between them.
    public let showsReleaseChoices: Bool
    /// The shown release's tracks by side, in playing order.
    public let trackGroups: [TrackGroup]
    /// Where the track that the page's request named sits among
    /// `trackGroups`' columns, which the page builds the row of whether or
    /// not it is in view; nil when the request named no track the shown
    /// release holds.
    public let revealedPlace: BridgeRevealedTrackPlace?

    /// The shown release's tracks in playing order.
    public var tracks: [Track] {
        trackGroups.flatMap(\.tracks)
    }

    public init(
        page: AlbumPageValue,
        reportingTo bugReporter: any BridgeBugReporter
    ) {
        album = page.head.album
        rating = page.head.rating
        releases = page.choices.releases
        shownRelease = ReleaseDetail(
            bridge: page.release,
            reportingTo: bugReporter
        )
        shownReleaseIndex = Int(page.choices.shownReleaseIndex)
        shownReleaseCanBecomePrimary = page.choices.shownReleaseCanBecomePrimary
        showsReleaseChoices = page.choices.showsReleaseChoices
        trackGroups = page.trackList.trackGroups.map(TrackGroup.init(from:))
        revealedPlace = page.trackList.revealedPlace
    }
}
