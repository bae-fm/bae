import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person opens a person's editor from the page's menu and works in it, in
/// a window of the test's own over a fake core (`FakePeopleState.runLibrary`),
/// where the artist is linked to no catalog.
///
/// Spec, §2.3, *Editing a person*: **Edit…** opens a dialog on a Mac, which
/// shows the person's kept pictures with **Browse sources…**, the fields, the
/// person's other names, then **Linked to**, where **Link <catalog>…** shows
/// for a catalog the person has no record in.
@MainActor
@Suite("Working in a person's editor")
struct PersonEditorInteractionTests {
    @Test("Edit… in the page's menu edits the person the page shows now")
    func editOpensTheEditor() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            run.handle.fakePeople.publishHead(
                BridgePersonHead(
                    personId: FakePeopleState.personId("Composer 01"),
                    name: "Composer 01",
                    picture: nil,
                    alsoKnownAs: nil,
                    linked: [],
                    unlinked: [.musicBrainz, .discogs]
                ),
                for: FakePeopleState.personId("Artist")
            )
            try await run.settled("the page to show Composer 01") {
                try run.listsHeading("Composer 01")
            }
            let more = try run.moreMenuPoint()

            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .editPerson,
                    settling: "the editor to open and the menu to close",
                    until: {
                        run.window.attachedSheet != nil
                            && OpenMenu.lines() == nil
                    }
                ) {
                    try await run.choose("Edit…", fromMenuAt: more)
                }

                let words = try run.layerWords(
                    in: try #require(run.window.attachedSheet)
                )
                for heading in ["Pictures", "Other names", "Linked to"] {
                    #expect(
                        words.contains(heading),
                        "the editor shows \(words)"
                    )
                }
                let edited = run.calls("personEditText.setId")
                #expect(edited.count == 1)
                #expect(edited.first?.hasPrefix("person-composer-01,") == true)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Cancel closes the editor")
    func cancelClosesTheEditor() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                _ = try await run.openPersonEditor()
                let cancel = try await run.layerControl(
                    named: "Cancel",
                    "the editor's Cancel"
                )

                let over = try await run.overBudget(
                    .cancelPersonEdit,
                    settling: "the editor to close",
                    until: { run.window.attachedSheet == nil }
                ) {
                    try run.press(cancel)
                }

                #expect(try run.listsHeading("Albums"))
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Browse sources… opens the person's pictures")
    func browseSourcesOpensThePictures() async throws {
        // Discogs has answered that it needs a key, and Wikimedia Commons is
        // still asked.
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            artistSources: BridgePersonSourcePictures(
                sections: [
                    BridgePictureSection(source: .discogs, state: .needsKey)
                ],
                asking: [.commons],
                unreachable: nil
            )
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let editor = try await run.openPersonEditor()
                let browse = try await run.layerControl(
                    named: "Browse sources…",
                    "the editor's Browse sources…"
                )

                let over = try await run.overBudget(
                    .personPictures(.browsePersonSources),
                    settling: "the pictures to open",
                    until: { editor.attachedSheet != nil }
                ) {
                    try run.press(browse)
                }

                let read = run.app.line.calls.all.filter {
                    $0.name == "subscribePersonSourcePictures"
                }
                #expect(read.count == 1, "the calls: \(run.app.line.calls.all)")
                #expect(read.first?.arguments == "person-artist")
                let pictures = try #require(editor.attachedSheet)
                let words = try run.layerWords(in: pictures)
                #expect(
                    words.contains { $0.hasPrefix("Kept") },
                    "the pictures show \(words)"
                )
                // The line that names the sources still asked is under the
                // sections of those that answered.
                let section = try await run.layerElement("Needs a key")
                let line = try await run.layerElement(
                    "Fetching pictures from Wikimedia Commons…"
                )
                #expect(
                    run.frame(of: section.node).maxY
                        <= run.frame(of: line.node).minY
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Link <catalog>… opens the artists the catalog lists")
    func linkOpensTheCatalogsArtists() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let editor = try await run.openPersonEditor()
                let link = try await run.layerControl(
                    containing: "Link MusicBrainz",
                    "the editor's Link MusicBrainz…"
                )

                let over = try await run.overBudget(
                    .openLinkCatalogSheet,
                    settling: "the catalog's artists to list",
                    until: { editor.attachedSheet != nil }
                ) {
                    try run.press(link)
                }

                let searched = run.app.line.calls.all.filter {
                    $0.name == "subscribeCatalogArtistSearch"
                }
                #expect(
                    searched.count == 1,
                    "the calls: \(run.app.line.calls.all)"
                )
                #expect(searched.first?.arguments == "musicBrainz, Artist")
                let sheet = try #require(editor.attachedSheet)
                let words = try run.layerWords(in: sheet)
                #expect(
                    words.contains { $0.contains("the test group") },
                    "the sheet shows \(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("+ Add adds the typed name to the other names")
    func addAddsTheTypedName() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let editor = try await run.openPersonEditor()
                try await run.type(
                    "Another Alias",
                    intoFieldOf: editor,
                    named: "Another name"
                )
                let add = try await run.layerControl(
                    named: "+ Add",
                    "the editor's + Add"
                )

                let over = try await run.overBudget(
                    .addOtherName,
                    settling: "the name to join the other names",
                    until: { true }
                ) {
                    try run.press(add)
                }

                let words = try run.layerWords(in: editor)
                #expect(
                    words.filter { $0 == "Other name" }.count == 1,
                    "the editor shows \(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
