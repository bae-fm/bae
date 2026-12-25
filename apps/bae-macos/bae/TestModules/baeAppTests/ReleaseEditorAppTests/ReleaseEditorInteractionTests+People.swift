import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The artist field and its dropdown in the editor. Spec §2.3, the artist
/// dropdown.
extension ReleaseEditorInteractionTests {
    @Test("A failed catalogs read says why in their people's place")
    func catalogsFailureShowsInTheDropdown() async throws {
        let clock = ManualClock()
        var people = EditorFixture.artistSearch()
        people.artistMatches[EditorFixture.addedArtist] = [
            EditorFixture.libraryPerson
        ]
        people.catalogPeople[EditorFixture.addedArtist] = .failure(
            Self.catalogsFailure
        )
        let line = try #require(DisplayError(Self.catalogsFailure)).line
        try await EditorFixture.open(
            handle: EditorFixture.handle(people: people),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            try await run.settled("the dropdown to say the catalogs failed") {
                try run.layerWords(in: add.window)
                    .contains { $0.contains(line) }
            }
            _ = try await run.layerControl(
                named: "Details",
                "the failed read's Details"
            )
            #expect(
                try !run.layerWords(in: add.window)
                    .contains { $0.hasPrefix("Loading") }
            )
            #expect(run.target.uiStore.alert.errors.isEmpty)

            let person = try await run.layerControl(
                containing: EditorFixture.libraryPerson.artist.name,
                "the library's person"
            )
            let over = try await run.overBudget(
                .releaseEditor(.addLibraryReleaseArtist)
            ) {
                try run.press(person)
                // A click in the found rows' scroll view lands after the
                // window first looks settled.
                try await Wait.until("the form to take the library's person") {
                    !run.calls("releaseEdit.withAlbumPeopleEdit").isEmpty
                }
            }
            let edit = BridgeCreditsEdit.add(
                credit: .picked(EditorFixture.libraryPerson.artist)
            )
            #expect(
                run.calls("releaseEdit.withAlbumPeopleEdit") == ["\(edit)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Details opens why the catalogs read failed")
    func catalogsFailureDetailsOpen() async throws {
        let clock = ManualClock()
        var people = EditorFixture.artistSearch()
        people.catalogPeople[EditorFixture.addedArtist] = .failure(
            Self.catalogsFailure
        )
        try await EditorFixture.open(
            handle: EditorFixture.handle(people: people),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            let details = try await run.layerControl(
                named: "Details",
                "the failed read's Details"
            )
            let over = try await run.overBudget(
                .releaseEditor(.openArtistCatalogsFailureDetails)
            ) {
                try run.press(details)
                try await run.settled("Details to open the failure's alert") {
                    add.window.attachedSheet != nil
                }
            }
            let alert = try #require(add.window.attachedSheet)
            #expect(
                try run.alertWords(in: alert)
                    .contains { $0.contains(Self.cause) }
            )
            HostedInput.press(try run.button("OK", of: alert))
            try await run.settled("the alert to close") {
                add.window.attachedSheet == nil
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The catalogs' next answer takes the failure's place")
    func catalogsAnswerReplacesTheFailure() async throws {
        let clock = ManualClock()
        var people = EditorFixture.artistSearch()
        people.catalogPeople[EditorFixture.addedArtist] = .failure(
            Self.catalogsFailure
        )
        let line = try #require(DisplayError(Self.catalogsFailure)).line
        let handle = EditorFixture.handle(people: people)
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            try await run.settled("the dropdown to say the catalogs failed") {
                try run.layerWords(in: add.window)
                    .contains { $0.contains(line) }
            }
            handle.fakePeople.publishCatalogPeople(
                .success(
                    .answered(people: [], unreachable: [.musicBrainz])
                ),
                for: EditorFixture.addedArtist
            )
            try await run.settled("the catalogs' answer to show") {
                try run.layerWords(in: add.window)
                    .contains { $0.contains("cannot reach") }
            }
            #expect(
                try !run.layerWords(in: add.window)
                    .contains { $0.contains(line) }
            )
            #expect(run.target.uiStore.alert.errors.isEmpty)
        }
    }

    private static let cause = "The catalogs stopped answering"

    private static let catalogsFailure = BridgeError.Diagnostic(
        category: .internal,
        detail: cause
    )
}

extension ReleaseEditorInteractionTests {
    @Test("The Add row stays in the dropdown of ten credits")
    func aLongPickerKeepsItsAddRow() async throws {
        let clock = ManualClock()
        let credits = PreviewData.libraryCredits(
            (1...10).map { "Guest \($0)" }
        )
        let handle = EditorFixture.handle(
            opening: EditorFixture.opening(
                albumArtists: BridgeArtistField(
                    standing: .library,
                    credits: credits
                )
            ),
            people: EditorFixture.artistSearch(),
            change: EditorFixture.answeringPeople(
                with: BridgeArtistField(
                    standing: .someNew(count: 1),
                    credits: credits + [Self.newStanding(Self.addedName)]
                )
            )
        )
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let field = try await run.layerControl(
                containing: "Guest 10",
                "the editor's artist field"
            )
            try run.press(field)
            let remove = try await run.layerControl(
                named: "Remove Guest 10",
                "the open artist dropdown"
            )
            let add = try await EditorFixture.typeArtist(
                in: remove.window,
                run: run,
                clock: clock
            )
            #expect(add.node.y >= 0)
            #expect(add.node.y + add.node.height <= add.window.frame.height)
            let over = try await run.overBudget(
                .releaseEditor(.addLibraryReleaseArtist)
            ) {
                try run.press(add)
            }
            EditorFixture.expectNewCreditCall(in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A press on a library person credits them")
    func creditsAFoundLibraryPerson() async throws {
        var people = EditorFixture.artistSearch()
        people.artistMatches[Self.addedName] = [EditorFixture.libraryPerson]
        let person = EditorFixture.libraryPerson.artist
        try await credits(
            found: person.name,
            people: people,
            answer: Self.keptAnd(
                BridgeStandingCredit(
                    credited: .picked(person),
                    standing: .library(image: nil)
                ),
                standing: .library
            ),
            sends: .add(credit: .picked(person)),
            shows: "Guest One, Guest Two, Guest Three, and \(person.name)"
        )
    }

    @Test("A press on a catalog's person credits them as a new person")
    func creditsACatalogPerson() async throws {
        let person = EditorFixture.catalogPerson(named: Self.addedName)
        var people = EditorFixture.artistSearch()
        people.catalogPeople[Self.addedName] = .success(
            .answered(people: [person], unreachable: nil)
        )
        try await credits(
            // The person's line, which the Add row does not say.
            found: "singer",
            people: people,
            answer: Self.keptAnd(
                Self.newStanding(Self.addedName),
                standing: .someNew(count: 1)
            ),
            sends: .add(credit: .cataloged(person)),
            shows: "Guest One, Guest Two, Guest Three, and Guest Four 1 new"
        )
    }

    @Test("A press on a suggested person credits them in place of a new one")
    func creditsASuggestedPersonInPlaceOfANewOne() async throws {
        let typed = PreviewData.artistCredit("Mara Quil")
        let suggested = BridgeExistingPerson(
            personId: "mara-quill",
            name: "Mara Quill",
            sortName: nil,
            musicbrainzArtistId: nil,
            discogsArtistId: nil
        )
        let handle = Self.handleSuggesting(suggested, for: typed)
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let field = try await run.layerControl(
                named: "Mara Quil New",
                "the editor's artist field"
            )
            try run.press(field)
            let person = try await run.layerControl(
                containing: suggested.name,
                "the suggested person"
            )
            let over = try await run.overBudget(
                .releaseEditor(.creditSuggestedPerson)
            ) {
                try run.press(person)
            }
            #expect(!person.window.isVisible)
            let words = try run.layerWords(in: sheet)
            #expect(words.contains(suggested.name), "\(words)")
            #expect(!words.contains { $0.contains("Mara Quil ") }, "\(words)")
            let edit = BridgeCreditsEdit.replace(
                credit: BridgeCreditPlace(at: 0, artist: typed.artist),
                artist: suggested
            )
            #expect(
                run.calls("releaseEdit.withAlbumPeopleEdit") == ["\(edit)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("The New badge of one new artist has the accent colour")
    func oneNewArtistBadgeShowsTheAccent() async throws {
        try await expectAccentBadge(
            BridgeArtistField(
                standing: .new,
                credits: [Self.newStanding("Guest One")]
            ),
            field: "Guest One New"
        )
    }

    @Test("The badge of several new artists has the accent colour")
    func severalNewArtistsBadgeShowsTheAccent() async throws {
        try await expectAccentBadge(
            BridgeArtistField(
                standing: .someNew(count: 2),
                credits: PreviewData.libraryCredits(["Guest One"]) + [
                    Self.newStanding("Guest Two"),
                    Self.newStanding(Self.addedName),
                ]
            ),
            field: "Guest One, Guest Two, and Guest Four 2 new"
        )
    }

    @Test("The artist field and its dropdown name their controls")
    func theFieldAndItsPickerNameTheirControls() async throws {
        let handle = EditorFixture.handle(
            opening: EditorFixture.opening(
                albumArtists: BridgeArtistField(
                    standing: .library,
                    credits: PreviewData.libraryCredits(["Mara Quill"])
                )
            ),
            people: EditorFixture.artistSearch()
        )
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let field = try await run.layerControl(
                named: "Mara Quill",
                "the editor's artist field"
            )
            try run.press(field)
            let remove = try await run.layerControl(
                named: "Remove Mara Quill",
                "the open artist dropdown"
            )
            let controls = try AccessibilityTree.layerNodes(in: remove.window)
                .filter { $0.role == "AXButton" || $0.role == "AXTextField" }
            let names = controls.flatMap(run.names)
            let removal = try #require(
                names.firstIndex(of: "Remove Mara Quill"),
                "\(names)"
            )
            let search = try #require(
                names.firstIndex(of: "Person"),
                "\(names)"
            )
            #expect(removal < search, "\(names)")
        }
    }

    @Test("The header names its controls in the board's order")
    func theHeaderNamesItsControlsInTheBoardsOrder() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let expected = [
                "Album title", "Guest One, Guest Two, and Guest Three",
                "Album year", "Year", "Number of CD",
            ]
            let named = try AccessibilityTree.layerNodes(in: sheet)
                .filter { $0.role != "AXStaticText" }
                .compactMap { node in
                    run.names(node).first(where: expected.contains)
                }
            #expect(named == expected)
        }
    }

    private static let addedName = EditorFixture.addedArtist

    private static func newStanding(_ name: String) -> BridgeStandingCredit {
        BridgeStandingCredit(
            credited: PreviewData.artistCredit(name),
            standing: .new(suggested: nil)
        )
    }

    /// A form whose one new credit `typed` suggests `person`, and which
    /// answers an edit of its artists with `person` credited.
    private static func handleSuggesting(
        _ person: BridgeExistingPerson,
        for typed: BridgeCredited
    ) -> FakeAppHandle {
        let new = BridgeStandingCredit(
            credited: typed,
            standing: .new(suggested: [
                BridgeSuggestedPerson(artist: person, image: nil)
            ])
        )
        let picked = BridgeStandingCredit(
            credited: .picked(person),
            standing: .library(image: nil)
        )
        return EditorFixture.handle(
            opening: EditorFixture.opening(
                albumArtists: BridgeArtistField(standing: .new, credits: [new])
            ),
            people: EditorFixture.artistSearch(),
            change: EditorFixture.answeringPeople(
                with: BridgeArtistField(standing: .library, credits: [picked])
            )
        )
    }

    /// The opening form's credits with `credit` after them.
    private static func keptAnd(
        _ credit: BridgeStandingCredit,
        standing: BridgePeopleStanding
    ) -> BridgeArtistField {
        BridgeArtistField(
            standing: standing,
            credits: PreviewData.libraryCredits(
                EditorFixture.kept + [EditorFixture.removed]
            ) + [credit]
        )
    }

    /// Types the added artist's name into the album artist's dropdown,
    /// presses the row that says `found`, and checks the edit the form takes
    /// and the field that shows its answer.
    private func credits(
        found: String,
        people: FakePeopleState,
        answer: BridgeArtistField,
        sends edit: BridgeCreditsEdit,
        shows: String
    ) async throws {
        let clock = ManualClock()
        let handle = EditorFixture.handle(
            people: people,
            change: EditorFixture.answeringPeople(with: answer)
        )
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            _ = try await EditorFixture.typedArtist(in: run, clock: clock)
            let row = try await run.layerControl(
                containing: found,
                "the found person's row"
            )
            let over = try await run.overBudget(
                .releaseEditor(.addLibraryReleaseArtist)
            ) {
                try run.press(row)
                // A click in the found rows' scroll view lands after the
                // window first looks settled.
                try await Wait.until("the form to take the person") {
                    !run.calls("releaseEdit.withAlbumPeopleEdit").isEmpty
                }
            }
            #expect(!row.window.isVisible)
            let words = try run.layerWords(in: sheet)
            #expect(words.contains(shows), "\(words)")
            #expect(
                run.calls("releaseEdit.withAlbumPeopleEdit") == ["\(edit)"]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Opens the editor on `artists` and checks that the closed field, named
    /// `name`, draws the app's accent, which only its badge can.
    private func expectAccentBadge(
        _ artists: BridgeArtistField,
        field name: String
    ) async throws {
        let handle = EditorFixture.handle(
            opening: EditorFixture.opening(albumArtists: artists)
        )
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let field = try await run.layerControl(
                named: name,
                "the editor's artist field"
            )
            #expect(try Self.drawsAccent(in: field), "\(name)")
        }
    }

    /// Whether a pixel of `control` has the standard accent's colour.
    private static func drawsAccent(in control: LayerControl) throws -> Bool {
        let content = try #require(control.window.contentView)
        let centre = content.convert(
            HostedInput.point(of: control.node, in: control.window, xOffset: 0),
            from: nil
        )
        let width = control.node.width
        let height = control.node.height
        let bitmap = try SnapshotTestSupport.bitmap(
            of: content,
            in: NSRect(
                x: centre.x - width / 2,
                y: centre.y - height / 2,
                width: width,
                height: height
            )
        )
        var resolved: NSColor?
        control.window.effectiveAppearance.performAsCurrentDrawingAppearance {
            resolved = AccentChoice.standard.appKitColor.usingColorSpace(.sRGB)
        }
        let accent = try #require(resolved)
        return try (0..<bitmap.pixelsHigh)
            .contains { y in
                try (0..<bitmap.pixelsWide)
                    .contains { x in
                        let colour = try #require(
                            bitmap.colorAt(x: x, y: y)?.usingColorSpace(.sRGB)
                        )
                        return abs(colour.redComponent - accent.redComponent)
                            < 0.1
                            && abs(
                                colour.greenComponent - accent.greenComponent
                            ) < 0.1
                            && abs(colour.blueComponent - accent.blueComponent)
                                < 0.1
                    }
            }
    }
}
