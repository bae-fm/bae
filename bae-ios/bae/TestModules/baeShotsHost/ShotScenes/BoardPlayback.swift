import BaeKit
import Foundation

/// What the playback boards show over the album grid: the receivers the Play
/// on sheet lists, a receiver's refusal, and the tracks the queue lists.
enum BoardPlayback {
    // MARK: Receivers

    /// Kitchen, the AirPlay receiver the pairing boards cast to.
    static let kitchen = BoardSettings.kitchen

    /// Living Room, Kitchen and Den receiver found, none of them playing.
    static let foundReceivers = [
        BoardSettings.livingRoom, BoardSettings.kitchen, BoardSettings.den,
    ]
    .map {
        BridgeListedCastReceiver(receiver: $0, isCasting: false)
    }

    /// Living Room playing a track, a receiver that takes no volume from
    /// bae.
    static let livingRoomWithoutVolume = BridgeCastReceiver(
        id: BoardSettings.livingRoom.id,
        name: BoardSettings.livingRoom.name,
        kind: BoardSettings.livingRoom.kind,
        model: nil,
        address: BoardSettings.livingRoom.address,
        takesVolume: false
    )

    /// Kitchen refusing more PIN attempts, as core words it.
    static var kitchenRefusal: (receiver: String, error: DisplayError) {
        (
            kitchen.name,
            DisplayError(
                line: BridgeErrorCategory.airPlayLockedOut(receiver: kitchen.name).localizedLine
            )
        )
    }

    /// A first pairing with a receiver that shows a four-digit PIN, as its
    /// last try went.
    static func pinRequest(lastTry: BridgeAirPlayCodeRefused? = nil) -> BridgeAirPlayCodeRequest {
        BridgeAirPlayCodeRequest(code: .pin(digits: 4), why: .firstPairing, lastTry: lastTry)
    }

    /// A first pairing with a receiver that wants a password.
    static let passwordRequest = BridgeAirPlayCodeRequest(
        code: .password,
        why: .firstPairing,
        lastTry: nil
    )

    // MARK: The queue

    /// The tracks in Up next: Margins of Northbound and Night Ferry of Driftwood.
    static let upNext = [
        entry("up-next-margins", "Margins", album: "Northbound", minutes: 4, seconds: 55),
        entry(
            "up-next-night-ferry",
            "Night Ferry",
            album: "Driftwood",
            minutes: 4,
            seconds: 36
        ),
    ]

    /// The tracks of Low Tide Hours the queue plays from, after the one
    /// playing.
    static let playingFrom = [
        entry("from-tin-roof", "Tin Roof", album: "Low Tide Hours", minutes: 5, seconds: 41),
        entry("from-margins", "Margins", album: "Low Tide Hours", minutes: 4, seconds: 55),
        entry(
            "from-weather-report-card",
            "Weather Report Card",
            album: "Low Tide Hours",
            minutes: 4,
            seconds: 36
        ),
    ]

    /// The queue's row for the track `title` of `album` by Mara Quill.
    private static func entry(
        _ id: String,
        _ title: String,
        album: String,
        minutes: UInt32,
        seconds: UInt32
    ) -> BridgeQueueEntry {
        BridgeQueueEntry(
            entryId: id,
            track: BridgeListedTrack(
                trackId: "\(id)-track",
                display: BridgeTrackDisplay(
                    title: title,
                    artistLine: .named("Mara Quill"),
                    albumId: BoardLibrary.id(album),
                    releaseId: BoardLibrary.id("\(album) release"),
                    albumTitle: album,
                    coverImage: BoardArtwork.ref(album)
                ),
                durationClock: BoardLibrary.clock(minutes, seconds),
                durationMs: (UInt64(minutes) * 60 + UInt64(seconds)) * 1_000,
                rating: .hidden
            )
        )
    }
}
