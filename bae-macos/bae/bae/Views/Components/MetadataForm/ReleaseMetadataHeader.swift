import BaeKit
import SwiftUI

/// Where one release field's settled value goes: a candidate draft persists
/// each field, a persisted-release session updates its working form.
struct ReleaseFieldWriter {
    let setField: @MainActor (BridgeCandidateEditField, String) async -> Void
    /// Every label row, after one is typed into, added or removed.
    let setLabels: @MainActor ([BridgeRawLabelEdit]) async -> Void
    /// Every barcode row, after one is typed into, added or removed.
    let setBarcodes: @MainActor ([String]) async -> Void
    /// A choice of what the pressing is, from one of the form's pickers.
    let setPressingFact: @MainActor (BridgePressingFactEdit) async -> Void
    let setAlbumPeople: @MainActor ([BridgeCredited]) async -> Void

    init(
        setField:
            @escaping @MainActor (
                BridgeCandidateEditField, String
            ) async -> Void,
        setLabels:
            @escaping @MainActor (
                [BridgeRawLabelEdit]
            ) async -> Void = { _ in },
        setBarcodes:
            @escaping @MainActor (
                [String]
            ) async -> Void = { _ in },
        setPressingFact:
            @escaping @MainActor (
                BridgePressingFactEdit
            ) async -> Void = { _ in },
        setAlbumPeople:
            @escaping @MainActor (
                [BridgeCredited]
            ) async -> Void = { _ in }
    ) {
        self.setField = setField
        self.setLabels = setLabels
        self.setBarcodes = setBarcodes
        self.setPressingFact = setPressingFact
        self.setAlbumPeople = setAlbumPeople
    }

}

/// The release header's sizes, shared with the surfaces that draw it and the
/// covers they pass in.
enum ReleaseMetadataLayout {
    /// The cover beside the album identity.
    static let coverSize: CGFloat = 132
    /// Between the header's blocks.
    static let blockSpacing = ThemeSpace.group
}

/// The shared editable release header: the caller's cover beside the album
/// identity, then the release facts.
struct ReleaseMetadataHeader<
    Cover: View,
    AudioFacts: View,
    AlbumRow: View
>: View {
    let values: BridgeRawReleaseEdit
    /// The media and details the pressing's Add menus offer, as core's read
    /// hands them beside `values`.
    let pressingOffers: BridgePressingOffers
    /// The album artists, each with its badge, as core's read found them;
    /// `nil` while the album names none.
    let albumPeople: BridgeArtistField?
    let writer: ReleaseFieldWriter
    let editingCommands: EditingCommitCommands
    /// Opens the live artist search the album artist field reads while open.
    let artistSearch: ArtistSearchOpener
    @ViewBuilder
    let cover: () -> Cover
    /// The audio's codec, rate and depth as the identity column's last line;
    /// empty where nothing has read the files.
    @ViewBuilder
    let audioFacts: () -> AudioFacts
    /// The album the release files under, the identity column's last row;
    /// empty where the surface draws it elsewhere.
    @ViewBuilder
    let albumRow: () -> AlbumRow

    var body: some View {
        VStack(alignment: .leading, spacing: ReleaseMetadataLayout.blockSpacing)
        {
            MacReleaseIdentity(
                values: values,
                albumPeople: albumPeople,
                writer: writer,
                editingCommands: editingCommands,
                artistSearch: artistSearch,
                cover: cover,
                audioFacts: audioFacts,
                albumRow: albumRow
            )
            MacReleaseFields(
                values: values,
                pressingOffers: pressingOffers,
                writer: writer,
                editingCommands: editingCommands
            )
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}

extension BridgePersonAssignment {
    /// The name this credit prints: a picked artist's chosen credit name or
    /// its own; a credit's printed name or its name.
    var displayName: String {
        switch self {
        case .picked(let artist, let creditName):
            creditName?.name ?? artist.name
        case .credit(let credit): credit.creditedAs ?? credit.name
        }
    }
}

extension BridgeCredited {
    /// A library artist in a new place of a credit list, printed by its own
    /// name.
    static func picked(_ artist: BridgeExistingPerson) -> Self {
        BridgeCredited(
            artist: .picked(artist: artist, creditName: nil),
            join: nil
        )
    }

    /// A typed name in a new place of a credit list.
    static func typed(_ name: String) -> Self {
        BridgeCredited(
            artist: .credit(
                credit: BridgeArtistCredit(
                    name: name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil,
                    creditedAs: nil
                )
            ),
            join: nil
        )
    }

    /// A person a catalog found, in a new place of a credit list: a new
    /// person by the catalog's name for them, linked to their record.
    static func cataloged(_ person: BridgeCatalogPerson) -> Self {
        let record = person.found.recordId
        return BridgeCredited(
            artist: .credit(
                credit: BridgeArtistCredit(
                    name: person.found.name,
                    sortName: nil,
                    musicbrainzArtistId: person.catalog == .musicBrainz
                        ? record : nil,
                    discogsArtistId: person.catalog == .discogs ? record : nil,
                    creditedAs: nil
                )
            ),
            join: nil
        )
    }
}

/// A badge beside an artist field's names: its words and its tone.
struct ArtistsBadge: Equatable {
    let label: String
    let tone: StatusTone
}

extension BridgePeopleStanding {
    /// The badge naming how a whole field's artists stand to the library,
    /// which is none when every artist is in the library. New and the count
    /// of the new artists draw in the accent, since the import adds them.
    var badge: ArtistsBadge? {
        switch self {
        case .library: nil
        case .new: ArtistsBadge(label: String(localized: "New"), tone: .accent)
        case .someNew(let count):
            ArtistsBadge(
                label: String(localized: "\(Int(count)) new"),
                tone: .accent
            )
        }
    }
}

/// A closed artist field's text: the names as one localized list and the
/// badge core's read gives the whole set, which is `nil` when every artist
/// is in the library.
struct ArtistAssignmentsSummary: Equatable {
    let names: String
    let identityBadge: ArtistsBadge?

    /// `nil` when the field names no artist, so the field shows its
    /// placeholder.
    init?(field: BridgeArtistField?) {
        guard let field else { return nil }
        names = bridgeCreditLine(credits: field.credits.map(\.credited)).text
        identityBadge = field.standing.badge
    }
}
