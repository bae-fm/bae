import Foundation

/// One release as the album page's release picker lists it.
public struct ReleaseChoice: Identifiable, Sendable {
    public let id: String
    /// What the picker calls the release, in the current locale.
    public let displayName: String

    public init(bridge: BridgeReleaseChoice) {
        id = bridge.id
        displayName = bridge.name.text
    }
}

/// What an album page's four reads last returned together, each as the bridge
/// gave it: the album's head, the choices among its releases, the shown
/// release and the shown release's tracks.
public struct AlbumPageValue: Sendable {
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
    public let releases: [ReleaseChoice]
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
    /// The track the request named, when the shown release holds it.
    public let revealedTrackId: String?

    /// The shown release's tracks in playing order.
    public var tracks: [Track] {
        trackGroups.flatMap(\.tracks)
    }

    public init(page: AlbumPageValue) {
        album = page.head.album
        rating = page.head.rating
        releases = page.choices.releases.map(ReleaseChoice.init(bridge:))
        shownRelease = ReleaseDetail(bridge: page.release)
        shownReleaseIndex = Int(page.choices.shownReleaseIndex)
        shownReleaseCanBecomePrimary = page.choices.shownReleaseCanBecomePrimary
        showsReleaseChoices = page.choices.showsReleaseChoices
        trackGroups = page.trackList.trackGroups.map(TrackGroup.init(from:))
        revealedTrackId = page.trackList.revealedTrackId
    }
}
