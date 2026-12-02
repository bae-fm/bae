import BaeKit
import SwiftUI

/// The artist field's dropdown: a `MacPickList` of people. A credit of the
/// field is a row ending in ✕, with a New chip when it adds a person. A New
/// credit's Suggested people, and the people the search found, are rows ending
/// in ›: a click anywhere on the row credits the person, by their own name,
/// and closes the dropdown, which never opens a person's page. The search is
/// its own live query, open while the dropdown is.
struct MacPeoplePicker: View {
    let field: BridgeArtistField?
    let artistSearch: ArtistSearchOpener
    let onChange: ([BridgeCredited]) -> Void
    /// Close the dropdown.
    let onClose: () -> Void

    @State
    private var query: String
    @State
    private var search: ArtistSearchResults?
    @Environment(\.debounceClock)
    private var debounceClock

    /// The picker open on `field`, with `query` already typed.
    init(
        field: BridgeArtistField?,
        artistSearch: @escaping ArtistSearchOpener,
        query: String = "",
        onChange: @escaping ([BridgeCredited]) -> Void,
        onClose: @escaping () -> Void
    ) {
        self.field = field
        self.artistSearch = artistSearch
        self.onChange = onChange
        self.onClose = onClose
        _query = State(initialValue: query)
    }

    var body: some View {
        MacPickList(
            query: $query,
            placeholder: "Find a person, or type a new name",
            fieldLabel: "Person",
            add: addWords,
            onAdd: addTypedPerson
        ) {
            ForEach(Array(credits.enumerated()), id: \.offset) {
                index,
                credit in
                let name = credit.credited.artist.displayName
                MacLibraryRow(
                    picture: credit.standing.image,
                    title: name,
                    chip: credit.standing.chip,
                    remove: .init(name: name) { remove(at: index) }
                )
            }
        } suggested: {
            ForEach(Array(credits.enumerated()), id: \.offset) {
                index,
                credit in
                if case .new(let suggested?) = credit.standing {
                    MacSearchSection("Suggested")
                    ForEach(suggested, id: \.artist.artistId) { person in
                        MacLibraryRowButton(
                            picture: person.image,
                            title: person.artist.name,
                            chevron: true,
                            action: { pick(person.artist, replacing: index) }
                        )
                    }
                }
            }
        } found: {
            if let error = search?.error {
                MacNotice(error: error)
            }
            if let list = search?.list {
                ForEach(0..<list.positionCount, id: \.self) { index in
                    foundPerson(list.row(at: index))
                        .task(
                            id: RowLoadID(epoch: list.loadEpoch, index: index)
                        ) {
                            await list.holdPage(containing: index)
                        }
                }
            }
        }
        .onChange(of: query) { search?.search(query) }
        .task {
            let opened = ArtistSearchResults(
                open: artistSearch,
                clock: debounceClock
            )
            search = opened
            if !typedName.isEmpty {
                opened.search(query)
            }
            await Task.untilCancelled()
            opened.close()
        }
    }

    /// One person the search found: their picture and name, and the other
    /// name the search matched, if it matched one; a row whose page has not
    /// answered yet is the loading row.
    private func foundPerson(_ result: BridgeArtistSearchResult?)
        -> some View
    {
        MacLibraryRowButton(
            picture: result?.image,
            title: result?.artist.name,
            subtitle: result?.matchedCreditName
                .map {
                    String(
                        localized: "Also credited as \($0)",
                        comment:
                            "Second line of a found person: the other name the search matched"
                    )
                },
            chevron: true,
            loading: result == nil,
            action: {
                if let result { pick(result.artist, replacing: nil) }
            }
        )
    }

    /// Each credit of the field with how it stands to the library, in the
    /// field's order.
    private var credits: [BridgeStandingCredit] { field?.credits ?? [] }

    /// The field's credits, which each edit changes and hands back whole.
    private var assignments: [BridgeCredited] { credits.map(\.credited) }

    private var typedName: String {
        query.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    /// The Add row's words, once something is typed.
    private var addWords: String? {
        typedName.isEmpty
            ? nil
            : String(
                localized: "Add “\(typedName)” as a new person",
                comment: "Last row of the artist dropdown: adds the typed name"
            )
    }

    private func remove(at index: Int) {
        var next = assignments
        next.remove(at: index)
        onChange(next)
    }

    /// Credit `person` in place of the credit at `index`, or after the
    /// field's credits, and close.
    private func pick(_ person: BridgeExistingArtist, replacing index: Int?) {
        var next = assignments
        let picked = BridgeCredited.picked(person)
        if let index {
            next[index] = BridgeCredited(
                artist: picked.artist,
                join: next[index].join
            )
        }
        else {
            next.append(picked)
        }
        onChange(next)
        onClose()
    }

    private func addTypedPerson() {
        guard !typedName.isEmpty else { return }
        onChange(assignments + [.typed(typedName)])
        onClose()
    }
}

extension BridgeArtistStanding {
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
