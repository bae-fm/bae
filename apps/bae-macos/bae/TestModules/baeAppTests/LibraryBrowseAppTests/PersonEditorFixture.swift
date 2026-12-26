import AppKit
import BaeKit
import FakeCore
import Testing

@testable import baeAppHost
@testable import baeTestSupport

/// The artist as the tests of their editor give them: with one other name, a
/// record at Discogs and none at MusicBrainz, one kept picture, and an English
/// bio in a library of two languages.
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
            originUrl: nil
        )
    }

    /// Opens the artist's editor from their page, with the keys, and runs
    /// `body` with the test's window and the editor's sheet. `pictures` are
    /// the pictures the artist keeps.
    static func open(
        pictures: [BridgePersonPicture] = [mainPicture],
        _ body: (HarnessWindow, NSWindow) async throws -> Void
    ) async throws {
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            artistPictures: pictures,
            editor: editor(),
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

    private static func editor() -> FakePersonEditor {
        let menu = BridgeTextMenu(rows: [], unreachable: nil)
        return FakePersonEditor(
            text: { _ in englishText() },
            sourceMenus: BridgePersonSourceMenus(
                name: menu,
                bio: menu,
                links: BridgeLinksMenu(rows: [], unreachable: nil)
            ),
            sourceImage: Data(),
            catalog: ["Artist": foundArtists()],
            editedHead: head(),
            linkedHead: head(unlinked: []),
            mergedHead: head()
        )
    }

    private nonisolated static func englishText() -> BridgePersonEditText {
        BridgePersonEditText(
            nameSource: .discogs,
            linksSource: nil,
            language: "en",
            bio: BridgePersonBio(text: "An English bio.", source: .wikipedia),
            links: [],
            languages: [
                BridgeEditLanguage(tag: "en", name: "English", selected: true),
                BridgeEditLanguage(
                    tag: "sv",
                    name: "Svenska",
                    selected: false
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
