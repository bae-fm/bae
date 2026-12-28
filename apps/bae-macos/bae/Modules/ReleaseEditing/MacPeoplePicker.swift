import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FormFields
import LibraryKit
import MacComponents
import SwiftUI

/// The artist field's dropdown: a `MacPickList` of people. A credit of the
/// field is a row ending in ✕, with a New chip when it adds a person. A New
/// credit's Suggested people, the library people the search found and the
/// people MusicBrainz and Discogs found that the library doesn't hold are rows
/// ending in ›: a click anywhere on the row credits the person, by their own
/// name, and closes the dropdown, which never opens a person's page. The
/// library search is its own live query, open while the dropdown is; the
/// catalogs' search starts once typing pauses, with a loading row in its
/// people's place until they answer, or the line that says MusicBrainz is busy
/// while it keeps the search waiting, and one line naming a catalog bae cannot
/// reach. A read that fails says why in its people's place, with Details.
struct MacPeoplePicker: View {
    @CountsBody(MacPeoplePicker.self)
    private var countsBody

    let field: BridgeArtistField?
    let artistSearch: ArtistSearchOpener
    let onChange: (BridgeCreditsEdit) -> Void
    /// Close the dropdown.
    let onClose: () -> Void

    /// The name typed, and the searches that follow it.
    @State
    private var searches: PeopleSearches
    @Environment(\.debounceClock)
    private var debounceClock
    @Environment(\.commandCount)
    private var commandCount
    @Environment(PersonSources.self)
    private var sources

    /// The picker open on `field`, with `query` already typed.
    init(
        field: BridgeArtistField?,
        artistSearch: @escaping ArtistSearchOpener,
        query: String = "",
        onChange: @escaping (BridgeCreditsEdit) -> Void,
        onClose: @escaping () -> Void
    ) {
        self.field = field
        self.artistSearch = artistSearch
        self.onChange = onChange
        self.onClose = onClose
        _searches = State(initialValue: PeopleSearches(text: query))
    }

    var body: some View {
        MacPickList(
            query: TextEdits($searches.text),
            placeholder: "Find a person, or type a new name",
            fieldLabel: "Person",
            note: unreachableLine,
            add: addWords,
            onAdd: addTypedPerson,
            foundList: { searches.library?.list?.loadEpoch },
            foundRows: { searches.library?.list },
            foundRevision: {
                FoundPeopleRevision(
                    library: searches.library?.list?.contentRevision,
                    cataloged: catalogAnswer?.people.map(\.found.recordId),
                    catalogsBusy: catalogsBusy
                )
            }
        ) {
            ForEach(Array(credits.enumerated()), id: \.offset) {
                index,
                credit in
                MacLibraryRow(
                    picture: credit.standing.image,
                    title: credit.credited.artist.displayName,
                    chip: credit.standing.chip,
                    remove: {
                        onChange(
                            .remove(credit: place(index, credit.credited))
                        )
                    }
                )
            }
        } suggested: {
            ForEach(Array(credits.enumerated()), id: \.offset) {
                index,
                credit in
                if case .new(let suggested?) = credit.standing {
                    MacSearchSection("Suggested")
                    ForEach(suggested, id: \.artist.personId) { person in
                        MacLibraryRowButton(
                            picture: person.image,
                            title: person.artist.name,
                            chevron: true,
                            action: {
                                pick(
                                    person.artist,
                                    replacing: place(index, credit.credited)
                                )
                            }
                        )
                    }
                }
            }
        } found: {
            if let error = searches.library?.error {
                failureNotice(error)
            }
            if let list = searches.library?.list {
                MacFoundPeople(list: list) { person in
                    pick(person, replacing: nil)
                }
            }
            if !typedName.isEmpty {
                catalogPeople
            }
        }
        .readTask {
            searches.open(
                library: artistSearch,
                sources: sources,
                clock: debounceClock,
                counting: commandCount
            )
            await Task.untilCancelled()
            searches.close()
        }
        .countsLayout(countsBody)
    }

    /// The people the catalogs found that the library doesn't hold, drawn as
    /// the library's are, or the loading row until the catalogs answer, which
    /// the busy line replaces while MusicBrainz keeps them waiting; why their
    /// read failed in their place.
    @ViewBuilder
    private var catalogPeople: some View {
        if let failure = searches.catalogs.failure {
            failureNotice(failure)
        }
        else if let answer = catalogAnswer {
            ForEach(answer.people, id: \.found.recordId) { person in
                MacLibraryRowButton(
                    remotePicture: person.found.says.thumbnail,
                    title: person.found.name,
                    subtitle: person.found.says.line,
                    chevron: true,
                    action: { pickCataloged(person) }
                )
                .keptRow(id: person.found.recordId)
            }
            if let page = answer.discogsPage {
                MacDiscogsDataNotice(page: page)
                    .padding(ThemeSpace.related)
                    .keptRow(id: page)
            }
        }
        else if catalogsBusy {
            MusicBrainzBusyLine()
                .padding(ThemeSpace.related)
        }
        else {
            MacLibraryRowButton(loading: true, action: {})
        }
    }

    /// Whether MusicBrainz keeps the catalogs' search waiting.
    private var catalogsBusy: Bool {
        guard case .searching(true) = searches.catalogs.value else {
            return false
        }
        return true
    }

    /// The catalogs' answer for the typed name; nil while nothing is typed,
    /// until they answer, and once their read has failed.
    private var catalogAnswer: CatalogAnswer? {
        guard !typedName.isEmpty, searches.catalogs.failure == nil,
            case .answered(let people, let unreachable, let discogsPage) =
                searches.catalogs.value
        else { return nil }
        return CatalogAnswer(
            people: people,
            unreachable: unreachable,
            discogsPage: discogsPage
        )
    }

    /// Why a search failed, in the place of the people it would have found.
    private func failureNotice(_ error: DisplayError) -> some View {
        MacNotice(error: error, look: .quiet)
    }

    /// The line naming the catalogs bae could not reach, in their people's
    /// place.
    private var unreachableLine: String? {
        guard let unreachable = catalogAnswer?.unreachable else { return nil }
        let names = unreachable.map { bridgeLookupCatalogName(catalog: $0) }
        return String(
            localized: "bae cannot reach \(names.formatted(.list(type: .or))).",
            comment:
                "The line in the artist dropdown where the catalogs' people would be, when bae cannot reach a catalog; %@ names the catalogs, as a list joined with or (MusicBrainz or Discogs)"
        )
    }

    /// Each credit of the field with how it stands to the library, in the
    /// field's order.
    private var credits: [BridgeStandingCredit] { field?.credits ?? [] }

    private var typedName: String { searches.name }

    /// The Add row's words, once something is typed.
    private var addWords: String? {
        typedName.isEmpty
            ? nil
            : String(
                localized: "Add “\(typedName)” as a new person",
                comment: "Last row of the artist dropdown: adds the typed name"
            )
    }

    /// The field's credit at `index`, as an edit of it names it.
    private func place(_ index: Int, _ credit: BridgeCredited)
        -> BridgeCreditPlace
    {
        BridgeCreditPlace(at: UInt32(index), artist: credit.artist)
    }

    /// Credit `person` in place of `credit`, or after the field's credits,
    /// and close.
    private func pick(
        _ person: BridgeExistingPerson,
        replacing credit: BridgeCreditPlace?
    ) {
        if let credit {
            onChange(.replace(credit: credit, artist: person))
        }
        else {
            onChange(.add(credit: .picked(person)))
        }
        onClose()
    }

    /// Credit `person`, a person a catalog found, as a new person linked to
    /// their record, after the field's credits, and close.
    private func pickCataloged(_ person: BridgeCatalogPerson) {
        onChange(.add(credit: .cataloged(person)))
        onClose()
    }

    private func addTypedPerson() {
        guard !typedName.isEmpty else { return }
        onChange(.add(credit: .typed(typedName)))
        onClose()
    }
}

/// What the catalogs answered for a typed name.
private struct CatalogAnswer {
    let people: [BridgeCatalogPerson]
    let unreachable: [BridgeLookupCatalog]?
    let discogsPage: URL?
}

/// The revision of the found people's rows: the library list's, the record ids
/// of the catalogs' people listed after the library's, in order, and whether
/// the busy line stands in their place.
private struct FoundPeopleRevision: Equatable {
    // periphery:ignore - tells revisions apart: compared, never read.
    let library: UInt64?
    // periphery:ignore - tells revisions apart: compared, never read.
    let cataloged: [String]?
    // periphery:ignore - tells revisions apart: compared, never read.
    let catalogsBusy: Bool
}

/// The people of the library that the search found, a row for each of its
/// list's. The rows are a view of their own, so that a delivery redraws them
/// and leaves the dropdown around them as it is.
private struct MacFoundPeople: View {
    @CountsBody(MacFoundPeople.self)
    private var countsBody

    let list: ArtistSearchList
    /// Credit the person whose row the person clicks.
    let onPick: (BridgeExistingPerson) -> Void

    var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        KeptListRows(list: list) { index in
            row(list.row(at: index))
        }
    }

    /// One person the search found: their picture and name, and the other
    /// name the search matched, if it matched one, else what MusicBrainz says
    /// of them; a row whose page has not answered yet is the loading row.
    private func row(_ result: BridgeArtistSearchResult?) -> some View {
        MacLibraryRowButton(
            picture: result?.image,
            title: result?.artist.name,
            subtitle: result?.matchedOtherName
                .map {
                    String(
                        localized: "Also known as \($0)",
                        comment:
                            "Second line of a found person: the other name the search matched"
                    )
                } ?? result?.says?.line,
            chevron: true,
            loading: result == nil,
            action: {
                if let result { onPick(result.artist) }
            }
        )
    }
}

extension BridgePersonStanding {
    /// The picture of the library artist a credit names, which a credit that
    /// adds a person has none of.
    var image: BridgeImageRef? {
        switch self {
        case .library(let image): image
        case .new: nil
        }
    }

    /// The chip after a credit's name: New for a person the credit adds.
    var chip: String? {
        switch self {
        case .library: nil
        case .new: String(localized: "New")
        }
    }
}
