import BaeKit
import BaeKitStore

/// What the form a release editor holds answers on its own, with no read of
/// the library: whether a save would write anything the editor did not open
/// on, why the form can't be saved, and the details the pressing's Add menus
/// offer. The session sets them after each change of the form, and equal
/// facts notify no view that reads them.
struct ReleaseFormFacts: Equatable, Sendable {
    var changed: Bool
    var invalid: BridgeValidationReason?
    var pressingOffers: BridgePressingOffers
}

/// One thing a release editor shows, which core reads with a live query of
/// its own.
enum ReleaseEditPart: CaseIterable, Sendable {
    case head
    case albumArtists
    case tracks
    case files
    case images
    case filedAlbum
    case filesToRead
}

/// One value a part's read delivered.
enum ReleaseEditPartValue: Sendable {
    /// The cover, the summary of the audio and the catalogs' records; `nil`
    /// once the form's release is gone.
    case head(BridgeReleaseEditHead?)
    case albumArtists(BridgeArtistField?)
    case tracks([BridgeTrackTableSide]?)
    case files([BridgeMappingFileRow]?)
    case images([BridgeReleaseImage]?)
    case filedAlbum(BridgeDraftAlbum?)
    case filesToRead([String]?)

    var part: ReleaseEditPart {
        switch self {
        case .head: .head
        case .albumArtists: .albumArtists
        case .tracks: .tracks
        case .files: .files
        case .images: .images
        case .filedAlbum: .filedAlbum
        case .filesToRead: .filesToRead
        }
    }
}

/// The reads of a release editor's parts, each delivering its part at once
/// and again after each change of the form or write that changes what that
/// part shows.
struct ReleaseEditPartReads: Sendable {
    let head: PulledValues<BridgeReleaseEditHead?>
    let albumArtists: PulledValues<BridgeArtistField?>
    let tracks: PulledValues<[BridgeTrackTableSide]?>
    let files: PulledValues<[BridgeMappingFileRow]?>
    let images: PulledValues<[BridgeReleaseImage]?>
    let filedAlbum: PulledValues<BridgeDraftAlbum?>
    let filesToRead: PulledValues<[String]?>

    /// Pull every part and hand each value to `onValue`, until the returned
    /// following stops.
    @MainActor
    func follow(
        onValue: @escaping @MainActor @Sendable (ReleaseEditPartValue) -> Void,
        onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) -> ReleaseEditFollowing {
        ReleaseEditFollowing(stops: [
            Self.follow(head, ReleaseEditPartValue.head, onValue, onError),
            Self.follow(
                albumArtists,
                ReleaseEditPartValue.albumArtists,
                onValue,
                onError
            ),
            Self.follow(tracks, ReleaseEditPartValue.tracks, onValue, onError),
            Self.follow(files, ReleaseEditPartValue.files, onValue, onError),
            Self.follow(images, ReleaseEditPartValue.images, onValue, onError),
            Self.follow(
                filedAlbum,
                ReleaseEditPartValue.filedAlbum,
                onValue,
                onError
            ),
            Self.follow(
                filesToRead,
                ReleaseEditPartValue.filesToRead,
                onValue,
                onError
            ),
        ])
    }

    @MainActor
    private static func follow<Value: Sendable>(
        _ read: PulledValues<Value>,
        _ part: @escaping @Sendable (Value) -> ReleaseEditPartValue,
        _ onValue:
            @escaping @MainActor @Sendable (ReleaseEditPartValue) ->
            Void,
        _ onError: @escaping @MainActor @Sendable (any Error) -> Void
    ) -> @MainActor () -> Void {
        let subscription = ScreenSubscription(
            read,
            onValue: { onValue(part($0)) },
            onError: onError
        )
        return { subscription.stop() }
    }
}

/// The pulls of every part of one release editor.
@MainActor
final class ReleaseEditFollowing {
    private let stops: [@MainActor () -> Void]

    fileprivate init(stops: [@MainActor () -> Void]) {
        self.stops = stops
    }

    /// Stop pulling every part and end its read.
    func stop() {
        for stop in stops { stop() }
    }
}
