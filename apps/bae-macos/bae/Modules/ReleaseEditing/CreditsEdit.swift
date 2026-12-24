import BaeKit

/// What the person does to a credit field. The field's host applies it to the
/// credits it shows when the change's turn comes, so an edit made before the
/// one before it is stored keeps that one.
public enum CreditsEdit: Sendable {
    /// Credit someone after the field's credits.
    case add(BridgeCredited)
    /// Credit a library person in place of one of the field's credits.
    case replace(BridgeCredited, with: BridgeExistingPerson)
    /// Take a credit out of the field.
    case remove(BridgeCredited)

    /// The credits of `field`, `nil` for a field that names none, with this
    /// edit made to them.
    public func applied(to field: BridgeArtistField?) -> [BridgeCredited] {
        applied(to: field?.credits.map(\.credited) ?? [])
    }

    func applied(to credits: [BridgeCredited]) -> [BridgeCredited] {
        var next = credits
        switch self {
        case .add(let credit):
            next.append(credit)
        case .replace(let credit, let person):
            if let index = Self.index(of: credit, in: next) {
                next[index].artist = BridgeCredited.picked(person).artist
            }
            else {
                // The credit is gone, and the person still asked to credit
                // `person`.
                next.append(.picked(person))
            }
        case .remove(let credit):
            // A credit that is gone is what the person asked for.
            if let index = Self.index(of: credit, in: next) {
                next.remove(at: index)
            }
        }
        return next
    }

    /// Where `credit` is among `credits`. A save drops the last credit's
    /// join, so a credit that has become the last one matches by its artist.
    private static func index(
        of credit: BridgeCredited,
        in credits: [BridgeCredited]
    ) -> Int? {
        credits.firstIndex(of: credit)
            ?? credits.firstIndex { $0.artist == credit.artist }
    }
}

/// What the person does to a track's row. A change of one value keeps the
/// other as the row has it.
enum TrackChange {
    case title(String)
    case artists(CreditsEdit)

    /// The track the person changed, `edited` as they saw it, with this change
    /// made to its row among `sides`, the rows shown now. Where `sides` has no
    /// such row, the change is made to `edited`.
    func applied(
        to edited: BridgeRawTrackEdit,
        in sides: [BridgeTrackTableSide]?
    ) -> BridgeRawTrackEdit {
        var track =
            sides?.flatMap(\.runs).flatMap(\.rows)
            .first { $0.track.id == edited.id }?
            .track ?? edited
        switch self {
        case .title(let title):
            track.title = title
        case .artists(let edit):
            // A track that takes the album's artists has none of its own.
            let own: [BridgeCredited] =
                switch track.personAssignments {
                case .explicit(let assignments): assignments
                case .albumPeople: []
                }
            track.personAssignments = .explicit(
                assignments: edit.applied(to: own)
            )
        }
        return track
    }
}
