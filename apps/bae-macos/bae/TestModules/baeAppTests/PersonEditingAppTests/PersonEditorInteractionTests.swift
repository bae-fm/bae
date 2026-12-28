import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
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
                    .personSheet(.editPerson),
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
                    .personSheet(.cancelPersonEdit),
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
                asking: .named(sources: [.commons]),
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
                    .personSheet(.openLinkCatalogSheet),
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
                    .personSheet(.addOtherName),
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

/// The other names, the linked records and the page under the editor.
extension PersonEditorInteractionTests {
    @Test("+ Add with blanks alone adds no name")
    func aBlankOtherNameIsNotAdded() async throws {
        try await PersonEditorFixture.open { run, editor in
            try await run.type(
                "  ",
                intoFieldOf: editor,
                named: "Another name"
            )
            let add = try #require(
                try AccessibilityTree.layerNodes(in: editor)
                    .first { run.names($0).contains("+ Add") }
            )
            #expect(!add.enabled)

            let over = try await run.overBudget(
                .personSheet(.addOtherName),
                settling: "the press on + Add to be handled",
                until: { true }
            ) {
                try run.press(LayerControl(window: editor, node: add))
            }

            #expect(try run.otherNameFields(in: editor) == 1)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Remove takes an other name away, and Save sends the removal")
    func removeTakesAnOtherNameAwayAndSaveSendsIt() async throws {
        try await PersonEditorFixture.open { run, editor in
            let remove = try await run.layerControl(
                named: "Remove",
                "the other name's Remove"
            )

            let over = try await run.overBudget(
                .personEditor(.removeOtherName),
                settling: "the name to leave the other names",
                until: { true }
            ) {
                try run.press(remove)
            }

            #expect(try run.otherNameFields(in: editor) == 0)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            try run.press(
                try await run.layerControl(named: "Save", "the editor's Save")
            )
            try await run.settled("the editor to close") {
                run.window.attachedSheet == nil
            }
            let edit = BridgePersonEdit(
                name: nil,
                nameChanges: [PersonEditorFixture.otherName.key: .remove],
                addedNames: [],
                texts: []
            )
            #expect(
                run.calls("editPerson")
                    == ["\(FakePeopleState.personId("Artist")), \(edit)"]
            )
        }
    }

    @Test("A press on a linked record opens its address")
    func aLinkedRecordOpensItsCatalogPage() async throws {
        try await PersonEditorFixture.open { run, _ in
            let record = try await run.layerElement("Discogs 284731")

            let over = try await run.overBudget(
                .personEditor(.openLinkedRecord),
                settling: "the record's address to open",
                until: { !run.openedLinks.addresses.isEmpty }
            ) {
                try run.press(record)
            }

            #expect(
                run.openedLinks.addresses.map(\.absoluteString)
                    == [PersonEditorFixture.discogsRecord.url]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The editor stays open on its person as the page shows another")
    func anEditorOutlivesThePageThatOpenedIt() async throws {
        try await PersonEditorFixture.open { run, editor in
            run.target.uiStore.openPerson(
                FakePeopleState.personId("Composer 01")
            )
            try await run.settled("the page to show Composer 01") {
                try run.listsHeading("Composer 01")
            }

            #expect(run.window.attachedSheet === editor)
            let words = try run.layerWords(in: editor)
            #expect(words.contains("Artist"), "the editor shows \(words)")
            #expect(try run.otherNameFields(in: editor) == 1)
        }
    }
}

/// The Link sheet the editor opens.
extension PersonEditorInteractionTests {
    @Test("Return in the Link sheet's name field searches for the name again")
    func returnInTheNameFieldSearchesAgain() async throws {
        try await PersonEditorFixture.open { run, editor in
            let sheet = try await run.openLinkSheet(over: editor)
            try await run.focusField(of: sheet, named: "Name")

            let over = try await run.overBudget(
                .personEditor(.searchLinkAgain),
                settling: "the artists to list again",
                until: {
                    try run.layerWords(in: sheet)
                        .contains { $0.contains("the test group") }
                }
            ) {
                try run.key(.return)
            }

            #expect(
                run.calls("subscribeCatalogArtistSearch")
                    == ["musicBrainz, Artist", "musicBrainz, Artist"]
            )
            #expect(run.calls("linkPersonCatalogRecord").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Link links the picked artist and closes the sheet")
    func linkLinksThePickedArtistAndCloses() async throws {
        try await PersonEditorFixture.open { run, editor in
            let sheet = try await run.openLinkSheet(over: editor)
            // The editor's tree lists the sheet's controls too, so the sheet
            // is named for each click to land in it.
            try run.press(
                try run.listedControl(
                    named: "Artist, the other one, mb-2",
                    in: sheet
                )
            )
            try await run.settled("the second artist to be picked")
            let link = try run.listedControl(named: "Link", in: sheet)

            let over = try await run.overBudget(
                .personEditor(.linkRecord),
                settling: "the sheet to close",
                until: { editor.attachedSheet == nil }
            ) {
                try run.press(link)
            }

            #expect(
                run.calls("linkPersonCatalogRecord")
                    == [
                        "\(FakePeopleState.personId("Artist")), musicBrainz, mb-2"
                    ]
            )
            #expect(run.window.attachedSheet === editor)
            let words = try run.layerWords(in: editor)
            #expect(
                !words.contains { $0.contains("Link MusicBrainz") },
                "the editor shows \(words)"
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A link that core refuses shows why and leaves the sheet open")
    func aLinkThatFailsKeepsTheSheet() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        try await PersonEditorFixture.open { run, editor in
            run.app.handle.fakePeople.linkRecordError.change { $0 = refusal }
            let sheet = try await run.openLinkSheet(over: editor)
            let link = try run.listedControl(named: "Link", in: sheet)

            let over = try await run.overBudget(
                .personEditor(.refuseLink),
                settling: "the refusal to show",
                until: { sheet.attachedSheet != nil }
            ) {
                try run.press(link)
            }

            try await run.closeAlert(
                saying: try #require(DisplayError(refusal)).line
            )
            #expect(editor.attachedSheet === sheet)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

/// The kept pictures.
extension PersonEditorInteractionTests {
    @Test("Cancel leaves a picture that the person added kept")
    func cancelAfterAddPictureLeavesThePictureKept() async throws {
        let chosen = FileManager.default.temporaryDirectory
            .appending(path: UUID().uuidString)
        let bytes = Data("picture".utf8)
        try bytes.write(to: chosen)
        defer {
            #expect(throws: Never.self) {
                try FileManager.default.removeItem(at: chosen)
            }
        }
        try await PersonEditorFixture.open { run, editor in
            run.panels.answer = .choose(chosen)
            let add = try await run.layerControl(
                named: "Add picture…",
                "the editor's Add picture…"
            )

            let over = try await run.overBudget(
                .personEditor(.addPictureFromEditor),
                settling: "the added picture to join the kept ones",
                until: { try run.keptPictures(in: editor).count == 2 }
            ) {
                try run.press(add)
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            try run.press(
                try await run.layerControl(
                    named: "Cancel",
                    "the editor's Cancel"
                )
            )
            try await run.settled("the editor to close") {
                run.window.attachedSheet == nil
            }

            #expect(
                run.calls("keepPersonPicture")
                    == [
                        "\(FakePeopleState.personId("Artist")), \(bytes.base64EncodedString())"
                    ]
            )
            #expect(run.calls("removePersonPicture").isEmpty)
            #expect(run.calls("editPerson").isEmpty)
        }
    }

    @Test("Use as main makes a kept picture the main one")
    func useAsMainMakesAKeptPictureTheMainOne() async throws {
        try await PersonEditorFixture.open(
            pictures: [
                PersonEditorFixture.mainPicture,
                PersonEditorFixture.picture("kept-2", isMain: false),
            ]
        ) { run, editor in
            let second = HostedInput.point(
                of: try run.keptPictures(in: editor)[1],
                in: editor,
                xOffset: 0
            )

            let over = try await run.overBudget(
                .personEditor(.useMainPictureFromEditor),
                settling: "the second picture to be the main one",
                until: {
                    try run.keptPictures(in: editor)
                        .map { $0.selected == true } == [false, true]
                }
            ) {
                try HostedInput.chooseFromContextMenu(
                    "Use as main",
                    at: second,
                    in: editor
                )
            }

            #expect(
                run.calls("setMainPersonPicture")
                    == ["\(FakePeopleState.personId("Artist")), kept-2"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Remove in a kept picture's menu takes the picture away")
    func removeTakesAKeptPictureAway() async throws {
        try await PersonEditorFixture.open(
            pictures: [
                PersonEditorFixture.mainPicture,
                PersonEditorFixture.picture("kept-2", isMain: false),
            ]
        ) { run, editor in
            let first = HostedInput.point(
                of: try run.keptPictures(in: editor)[0],
                in: editor,
                xOffset: 0
            )

            let over = try await run.overBudget(
                .personEditor(.removePictureFromEditor),
                settling: "the picture to leave the kept ones",
                until: { try run.keptPictures(in: editor).count == 1 }
            ) {
                try HostedInput.chooseFromContextMenu(
                    "Remove",
                    at: first,
                    in: editor
                )
            }

            #expect(
                run.calls("removePersonPicture")
                    == ["\(FakePeopleState.personId("Artist")), kept-1"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

/// The Source menu of the bio, which lists what the sources offer for the
/// language the editor shows.
extension PersonEditorInteractionTests {
    @Test("A picked source fills the field, and Save sends it with the text")
    func aPickedSourceFillsTheFieldAndIsSavedWithIt() async throws {
        @Sendable
        func menus(_: String?) -> BridgePersonSourceMenus {
            PersonEditorFixture.sourceMenus(
                bio: [(.discogs, "A bio from Discogs.")]
            )
        }
        try await PersonEditorFixture.open(menus: menus) { run, editor in
            let popUp = try run.popUp(showing: "Wikipedia", in: editor)
            let opened = try await run.overBudget(
                .personEditor(.openSourceMenu),
                settling: "the menu to list the sources",
                until: { OpenMenu.line("Discogs") != nil }
            ) {
                try run.press(popUp)
            }
            #expect(opened.isEmpty, "\(opened.joined(separator: "\n"))")

            let picked = try await run.overBudget(
                .personEditor(.pickSource),
                settling: "the picked bio to show",
                until: {
                    try run.layerWords(in: editor)
                        .contains("A bio from Discogs.")
                }
            ) {
                try OpenMenu.press("Discogs")
            }
            #expect(
                try !run.layerWords(in: editor).contains("An English bio.")
            )
            #expect(picked.isEmpty, "\(picked.joined(separator: "\n"))")

            try run.press(
                try await run.layerControl(named: "Save", "the editor's Save")
            )
            try await run.settled("the editor to close") {
                run.window.attachedSheet == nil
            }
            let edit = BridgePersonEdit(
                name: nil,
                nameChanges: [:],
                addedNames: [],
                texts: [
                    BridgeLanguageTextEdit(
                        language: "en",
                        bio: BridgeBioEdit(
                            text: "A bio from Discogs.",
                            picked: .discogs
                        ),
                        links: nil
                    )
                ]
            )
            #expect(
                run.calls("editPerson")
                    == ["\(FakePeopleState.personId("Artist")), \(edit)"]
            )
        }
    }

    /// A person who links no record has one line that says so in place of
    /// source rows, and the arrow keys pick nothing.
    @Test("The arrow keys pick nothing in a source menu with no linked record")
    func theArrowKeysPickNothingInASourceMenuWithNoLinkedRecord() async throws {
        @Sendable
        func menus(_: String?) -> BridgePersonSourceMenus { .noLinkedRecord }
        try await PersonEditorFixture.open(menus: menus) { run, editor in
            try run.press(try run.popUp(showing: "Wikipedia", in: editor))
            try await run.settled("the menu to say no record is linked") {
                OpenMenu.titles() == ["No linked record"]
            }
            for key: HostedInput.Key in [.downArrow, .upArrow, .return] {
                try HostedInput.dispatch(key, in: editor)
                try await run.settled()
                #expect(OpenMenu.titles() == ["No linked record"])
            }
            #expect(try run.layerWords(in: editor).contains("An English bio."))
            try HostedMenus.close()
        }
    }

    @Test("A late answer with the English bio's sources changes nothing")
    func aChangeOfLanguageLeavesALateSourceAnswerUnshown() async throws {
        @Sendable
        func menus(_ language: String?) -> BridgePersonSourceMenus {
            PersonEditorFixture.sourceMenus(
                bio: language == "sv"
                    ? [] : [(.wikipedia, "A bio from before.")]
            )
        }
        try await PersonEditorFixture.open(menus: menus) { run, editor in
            run.app.line.hold(call: "subscribePersonSourceMenus")
            try run.press(try run.popUp(showing: "Wikipedia", in: editor))
            try await run.settled("the menu to open") {
                OpenMenu.lines() != nil
            }
            try HostedMenus.close()
            try await run.settled("the menu to close")

            let svenska = try run.radio("Svenska", in: editor)
            let over = try await run.overBudget(
                .personEditor(.changeEditLanguage),
                settling: "the Swedish bio to show",
                until: {
                    try run.layerWords(in: editor).contains("En svensk bio.")
                }
            ) {
                try run.press(svenska)
            }
            run.app.line.release(call: "subscribePersonSourceMenus")
            try await run.settled("the late sources to arrive")

            #expect(OpenMenu.lines() == nil)
            let words = try run.layerWords(in: editor)
            #expect(words.contains("En svensk bio."))
            #expect(!words.contains("A bio from before."))
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A menu opened before the Swedish text lists the Swedish sources")
    func anOpenMenuAsksTheSourcesOfTheLanguageThatArrives() async throws {
        @Sendable
        func menus(_ language: String?) -> BridgePersonSourceMenus {
            PersonEditorFixture.sourceMenus(
                bio: [
                    (
                        .wikipedia,
                        language == "sv"
                            ? "Ett svenskt val." : "An English choice."
                    )
                ]
            )
        }
        try await PersonEditorFixture.open(menus: menus) { run, editor in
            let svenska = try run.radio("Svenska", in: editor)
            let popUp = try run.popUp(showing: "Wikipedia", in: editor)

            // The fake answers as the test waits, so both clicks come before
            // the Swedish text.
            let over = try await run.overBudget(
                .personEditor(.openSourceMenuBeforeLanguage),
                settling: "the menu to list the Swedish source",
                until: {
                    OpenMenu.line("Wikipedia")?.accessibilityHelp()
                        == "Ett svenskt val."
                }
            ) {
                try run.press(svenska)
                try run.press(popUp)
            }

            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(
                run.calls("subscribePersonSourceMenus").last
                    == "\(FakePeopleState.personId("Artist")), sv"
            )
            try HostedMenus.close()
        }
    }
}
