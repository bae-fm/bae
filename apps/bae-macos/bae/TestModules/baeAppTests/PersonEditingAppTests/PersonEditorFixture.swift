import AppKit
import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baePeopleTestSupport
@testable import baeTestSupport

/// The artist as the tests of their editor give them: with one other name, a
/// record at Discogs and none at MusicBrainz, one kept picture, and a bio in each
/// of the library's two languages.
@MainActor
enum PersonEditorFixture {
    static let otherName = BridgeOtherName(key: "m quill", name: "M. Quill")

    static let discogsRecord = BridgeLinkedRecord(
        catalog: .discogs,
        recordId: "284731",
        url: "https://www.discogs.com/artist/284731"
    )

    static let mainPicture = picture("kept-1", isMain: true)

    static func picture(_ id: String, isMain: Bool) -> BridgePersonPicture {
        BridgePersonPicture(
            pictureId: id,
            image: nil,
            isMain: isMain,
            originUrl: nil,
            discogsPage: nil
        )
    }

    /// Opens the artist's editor from their page, with the keys, and runs
    /// `body` with the test's window and the editor's sheet. `pictures` are
    /// the pictures the artist keeps, and `menus` gives what the sources offer
    /// for a language, which is nil until the person picks one.
    static func open(
        pictures: [BridgePersonPicture] = [mainPicture],
        menus: @escaping @Sendable (String?) -> BridgePersonSourceMenus = {
            _ in sourceMenus(bio: [])
        },
        _ body: (HarnessWindow, NSWindow) async throws -> Void
    ) async throws {
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            artistPictures: pictures,
            editor: editor(menus: menus),
            change: giveHead
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                try await body(run, try await run.openPersonEditor())
            }
        }
    }

    private static func giveHead(_ state: inout FakePeopleState) {
        state.persons[0].head = head()
    }

    /// Sources that offer the texts of `bio` as the artist's bio, and nothing
    /// for the name and the links.
    nonisolated static func sourceMenus(
        bio: [(BridgePersonSource, String)]
    ) -> BridgePersonSourceMenus {
        BridgePersonSourceMenus(
            name: BridgeTextMenu(rows: [], unreachable: nil),
            bio: BridgeTextMenu(
                rows: bio.map { source, text in
                    BridgeTextMenuRow(
                        source: source,
                        state: .gives(value: text)
                    )
                },
                unreachable: nil
            ),
            links: BridgeLinksMenu(rows: [], unreachable: nil)
        )
    }

    private static func head(
        unlinked: [BridgeLookupCatalog] = [.musicBrainz]
    ) -> BridgePersonHead {
        BridgePersonHead(
            personId: FakePeopleState.personId("Artist"),
            name: "Artist",
            picture: nil,
            alsoKnownAs: [otherName],
            linked: [discogsRecord],
            unlinked: unlinked
        )
    }

    private static func editor(
        menus: @escaping @Sendable (String?) -> BridgePersonSourceMenus
    ) -> FakePersonEditor {
        FakePersonEditor(
            text: { editText($0 ?? "en") },
            sourceMenus: menus,
            sourceImage: Data(),
            catalog: ["Artist": foundArtists()],
            editedHead: head(),
            linkedHead: head(unlinked: []),
            mergedHead: head()
        )
    }

    private nonisolated static func editText(
        _ language: String
    ) -> BridgePersonEditText {
        BridgePersonEditText(
            nameSource: .discogs,
            linksSource: nil,
            language: language,
            bio: BridgePersonBio(
                text: language == "sv" ? "En svensk bio." : "An English bio.",
                source: .wikipedia
            ),
            links: [],
            languages: [
                BridgeEditLanguage(
                    tag: "en",
                    name: "English",
                    selected: language == "en"
                ),
                BridgeEditLanguage(
                    tag: "sv",
                    name: "Svenska",
                    selected: language == "sv"
                ),
            ]
        )
    }

    /// MusicBrainz's answer to a search for the artist's name: two artists,
    /// of which the first is selected.
    private static func foundArtists() -> BridgeCatalogSearchState {
        .found(
            matches: [
                ("mb-1", "the test group"), ("mb-2", "the other one"),
            ]
            .map { recordId, disambiguation in
                BridgeCatalogArtistMatch(
                    recordId: recordId,
                    name: "Artist",
                    says: .musicBrainz(
                        disambiguation: disambiguation,
                        kind: nil,
                        country: nil,
                        begin: nil,
                        end: nil
                    )
                )
            },
            selectedRecordId: "mb-1"
        )
    }
}
