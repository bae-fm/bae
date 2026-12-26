import BaeKit
import BaeKitStore
import FakeCore

// What a shot album's four reads return, for the fixtures and tests that
// answer those reads with it.

extension PreviewAlbum {
    /// Returns this album with the release that core shows when a request
    /// chooses `chosenReleaseId`. Core shows the chosen release if the
    /// album holds it, otherwise the primary release, which a fixture
    /// lists first.
    func showing(chosenReleaseId: String?) -> PreviewAlbum {
        var album = self
        album.shownReleaseIndex =
            releases.firstIndex { $0.id == chosenReleaseId } ?? 0
        return album
    }

    /// What the head read returns.
    var head: BridgeAlbumHead {
        BridgeAlbumHead(album: album, rating: rating)
    }

    /// What the release choices read returns.
    var choices: BridgeAlbumReleaseChoices {
        BridgeAlbumReleaseChoices(
            releases: releases.map {
                BridgeReleaseChoice(
                    id: $0.id,
                    name: $0.name,
                    holdsCurrentTrack: false
                )
            },
            shownReleaseIndex: UInt32(shownReleaseIndex),
            shownReleaseCanBecomePrimary: shownReleaseIndex > 0,
            showsReleaseChoices: releases.count > 1
        )
    }

    /// What the track list read returns.
    var trackList: BridgeAlbumTrackList {
        BridgeAlbumTrackList(
            trackGroups: trackGroups,
            revealedPlace: nil
        )
    }

    /// What the four reads return together.
    var page: AlbumPageValue {
        AlbumPageValue(
            head: head,
            choices: choices,
            release: shownRelease,
            trackList: trackList
        )
    }

    /// The page as the Mac page draws it.
    var detail: AlbumDetail {
        AlbumDetail(page: page, reportingTo: BugReports(RecordingBugReporter()))
    }
}
