import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI

@testable import Fixtures
@testable import MacComponents
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport

extension ShotScene {
    /// What the album artist field's people picker shows: the credits of the
    /// field alone, a search that found library and catalog people, the same
    /// search while the catalogs answer, with the catalogs out of reach and
    /// with their read failed, a typed new person, and the people suggested
    /// for a new credit.
    public enum ArtistPickerExample {
        case open, searching, catalogsAnswering, catalogsBusy,
            catalogsUnreachable, catalogsFailed, typedNew, suggested

        /// Whether the person has typed into the picker's search.
        var searches: Bool {
            switch self {
            case .searching, .catalogsAnswering, .catalogsBusy,
                .catalogsUnreachable, .catalogsFailed:
                true
            case .open, .typedNew, .suggested: false
            }
        }
    }

    /// The album artists the field of `example` holds.
    static func artistPickerField(_ example: ArtistPickerExample)
        -> BridgeArtistField
    {
        func mara(join: String?) -> BridgeStandingCredit {
            BridgeStandingCredit(
                credited: BridgeCredited(
                    artist: PreviewData.boardArtist("Mara Quill").artist,
                    join: join
                ),
                standing: .library(image: artistImage("Mara Quill"))
            )
        }
        func added(_ name: String, suggested: [BridgeSuggestedPerson]?)
            -> BridgeStandingCredit
        {
            BridgeStandingCredit(
                credited: PreviewData.artistCredit(name),
                standing: .new(suggested: suggested)
            )
        }
        switch example {
        case .open, .searching, .catalogsAnswering, .catalogsBusy,
            .catalogsUnreachable, .catalogsFailed:
            return BridgeArtistField(
                standing: .library,
                credits: [mara(join: nil)]
            )
        case .typedNew:
            return BridgeArtistField(
                standing: .someNew(count: 1),
                credits: [
                    mara(join: " & "), added("Juno Vale", suggested: nil),
                ]
            )
        case .suggested:
            return BridgeArtistField(
                standing: .new,
                credits: [
                    added(
                        "Juno Vale",
                        suggested: [
                            BridgeSuggestedPerson(
                                artist: person("Juno Vale", id: "juno-vale-1"),
                                image: artistImage("Juno Vale")
                            ),
                            BridgeSuggestedPerson(
                                artist: person("Juno Vale", id: "juno-vale-2"),
                                image: nil
                            ),
                        ]
                    )
                ]
            )
        }
    }

    /// The people picker, hanging from the middle of what opens it.
    public static func artistPicker(_ example: ArtistPickerExample)
        -> some View
    {
        MacPeoplePicker(
            field: artistPickerField(example),
            artistSearch: artistPickerSearch,
            query: example.searches ? artistPickerQuery : "",
            onChange: { _ in },
            onClose: {}
        )
        .environment(\.debounceClock, artistPickerClock)
        .environment(artistPickerSources(example))
    }

    static let artistPickerQuery = "Mara"
    static var artistPickerClock: DebounceClock { DebounceClock(NoWaitClock()) }

    static var artistPickerSearch: ArtistSearchOpener {
        let found = [
            BridgeArtistSearchResult(
                artist: person("Mara Quill", id: "board-artist-Mara Quill"),
                image: artistImage("Mara Quill"),
                matchedOtherName: "Mara Quil",
                says: nil
            ),
            BridgeArtistSearchResult(
                artist: person("Mara Quill Quartet", id: "mara-quill-quartet"),
                image: artistImage("Mara Quill Quartet"),
                matchedOtherName: nil,
                says: .musicBrainz(
                    disambiguation: "jazz quartet",
                    kind: .group,
                    country: "NO",
                    begin: "2004",
                    end: "2015"
                )
            ),
        ]
        return { _ in .fixed(found, answers: UnansweredCount()) }
    }

    static func artistPickerSources(_ example: ArtistPickerExample)
        -> PersonSources
    {
        let catalogAnswer = catalogPeople(example)
        return PersonSources(
            catalogPeople: { _ in .fixed(try catalogAnswer.get()) },
            // The board names the picture a Discogs thumbnail serves.
            pictureBytes: { try BoardArtwork.data(named: $0) }
        )
    }

    /// Where the catalogs' search for the typed name stands in `example`: the
    /// people MusicBrainz and Discogs found, still searching, neither
    /// reachable, or its read failed.
    private static func catalogPeople(_ example: ArtistPickerExample)
        -> Result<BridgeCatalogPeopleState, BridgeError>
    {
        switch example {
        case .catalogsAnswering:
            return .success(.searching(musicbrainzBusy: false))
        case .catalogsBusy:
            return .success(.searching(musicbrainzBusy: true))
        case .catalogsUnreachable:
            return .success(
                .answered(
                    people: [],
                    unreachable: [.musicBrainz, .discogs],
                    discogsPage: nil
                )
            )
        case .catalogsFailed:
            return .failure(
                .Diagnostic(category: .database, detail: "disk I/O error")
            )
        default:
            let found = BridgeCatalogPeopleState.answered(
                people: [
                    BridgeCatalogPerson(
                        found: BridgeCatalogArtistMatch(
                            recordId: "mara-quell-mb",
                            name: "Mara Quell",
                            says: .musicBrainz(
                                disambiguation: "singer-songwriter",
                                kind: .person,
                                country: "CA",
                                begin: "1990",
                                end: nil
                            )
                        ),
                        credit: catalogCredit(
                            "Mara Quell",
                            musicbrainz: "mara-quell-mb"
                        )
                    ),
                    BridgeCatalogPerson(
                        found: BridgeCatalogArtistMatch(
                            recordId: "4242",
                            name: "Mara Quinn",
                            says: .discogs(thumbnail: "Mara Quinn")
                        ),
                        credit: catalogCredit("Mara Quinn", discogs: "4242")
                    ),
                ],
                unreachable: nil,
                discogsPage: ShotScene.boardDiscogsPage
            )
            return .success(found)
        }
    }

    /// The credit picking a catalog's person `name` makes, linked to their
    /// record.
    private static func catalogCredit(
        _ name: String,
        musicbrainz: String? = nil,
        discogs: String? = nil
    ) -> BridgeArtistCredit {
        BridgeArtistCredit(
            name: name,
            sortName: nil,
            musicbrainzArtistId: musicbrainz,
            discogsArtistId: discogs,
            creditedAs: nil
        )
    }

    /// The picture of the artist `name`, which the scene's images serve by
    /// the art its id names.
    private static func artistImage(_ name: String) -> BridgeImageRef {
        BridgeImageRef(id: name, version: "1", imageType: .artist)
    }

    /// `popover` hanging from the middle of the 140 point control that a
    /// component's preview row draws it under.
    public static func hangingFromPreviewControl(
        @ViewBuilder popover: () -> some View
    ) -> some View {
        let gap: CGFloat = 8
        return VStack(spacing: 0) {
            Color.clear.frame(width: 140, height: 22)
            MacPopoverInPlace(arrowSide: .top) {
                popover()
            }
            .padding(
                .top,
                gap - MacPopoverMetrics.arrowLength
                    - MacPopoverMetrics.shadowRoom
            )
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }
}

/// A clock whose sleeps end at once, so that a search a shot starts has its
/// results before the shot is taken.
private struct NoWaitClock: Clock {
    var now: ContinuousClock.Instant { ContinuousClock().now }
    var minimumResolution: Duration { .zero }

    func sleep(
        until deadline: ContinuousClock.Instant,
        tolerance: Duration?
    ) async throws {}
}
