import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §2.3, *Editing a person* and *A person's pictures*: while a busy
/// MusicBrainz keeps the sources, the Link sheet's search or its link waiting,
/// the open source menu, the pictures sheet and the Link sheet say so.
extension PersonEditorInteractionTests {
    private static let busy = "MusicBrainz is busy. Waiting…"

    @Test("A source menu says MusicBrainz is busy while its sources ask")
    func aSourceMenuSaysMusicBrainzIsBusy() async throws {
        @Sendable
        func notBusy(_: String?) -> BridgePersonSourceMenus {
            Self.askingMenus(busy: false)
        }
        try await PersonEditorFixture.open(menus: notBusy) { run, editor in
            @MainActor
            func publish(busy: Bool) {
                run.handle.fakePeople.publishSourceMenus(
                    Self.askingMenus(busy: busy),
                    for: FakePeopleState.personId("Artist")
                )
            }
            try run.press(try run.popUp(showing: "Wikipedia", in: editor))
            try await run.settled("the menu to list the source it asks") {
                OpenMenu.line("MusicBrainz") != nil
            }
            #expect(OpenMenu.line(Self.busy) == nil)

            var over = try await run.overBudget(
                .personEditor(.showSourceMenuBusy)
            ) {
                publish(busy: true)
            }
            #expect(OpenMenu.line(Self.busy) != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            over = try await run.overBudget(
                .personEditor(.hideSourceMenuBusy)
            ) {
                publish(busy: false)
            }
            #expect(OpenMenu.line(Self.busy) == nil)
            #expect(OpenMenu.line("MusicBrainz") != nil)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            try HostedMenus.close()
        }
    }

    @Test("The pictures sheet says MusicBrainz is busy in the fetching line")
    func thePicturesSheetSaysMusicBrainzIsBusy() async throws {
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            artistSources: Self.pictures(asking: Self.askingMusicBrainz)
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let editor = try await run.openPersonEditor()
                try run.press(
                    try await run.layerControl(
                        named: "Browse sources…",
                        "the editor's Browse sources…"
                    )
                )
                try await run.settled("the pictures to open") {
                    editor.attachedSheet != nil
                }
                _ = try await run.layerElement(Self.fetching)
                let pictures = try #require(editor.attachedSheet)

                var over = try await run.overBudget(
                    .personPictures(.showPicturesBusy)
                ) {
                    run.handle.fakePeople.publishSourcePictures(
                        Self.pictures(asking: .musicBrainzBusy),
                        for: FakePeopleState.personId("Artist")
                    )
                }
                var words = try run.layerWords(in: pictures)
                #expect(
                    words.contains(Self.busy) && !words.contains(Self.fetching),
                    "the pictures show \(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

                over = try await run.overBudget(
                    .personPictures(.hidePicturesBusy)
                ) {
                    run.handle.fakePeople.publishSourcePictures(
                        Self.pictures(asking: Self.askingMusicBrainz),
                        for: FakePeopleState.personId("Artist")
                    )
                }
                words = try run.layerWords(in: pictures)
                #expect(
                    words.contains(Self.fetching) && !words.contains(Self.busy),
                    "the pictures show \(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The Link sheet says MusicBrainz is busy while its search waits")
    func theLinkSheetSaysMusicBrainzIsBusy() async throws {
        try await PersonEditorFixture.open(
            search: .searching(musicbrainzBusy: false)
        ) { run, editor in
            let sheet = try await run.openLinkSheet(
                over: editor,
                listing: false
            )
            try await run.settled("the catalog to be searched") {
                !run.calls("subscribeCatalogArtistSearch").isEmpty
            }

            var over = try await run.overBudget(
                .personEditor(.showLinkSearchBusy)
            ) {
                run.handle.fakePeople.publishArtistSearch(
                    .searching(musicbrainzBusy: true)
                )
            }
            var words = try run.layerWords(in: sheet)
            #expect(words.contains(Self.busy), "the sheet shows \(words)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            over = try await run.overBudget(
                .personEditor(.hideLinkSearchBusy)
            ) {
                run.handle.fakePeople.publishArtistSearch(
                    .searching(musicbrainzBusy: false)
                )
            }
            words = try run.layerWords(in: sheet)
            #expect(!words.contains(Self.busy), "the sheet shows \(words)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            // A search whose read fails runs no more, so the line goes.
            run.handle.fakePeople.publishArtistSearch(
                .searching(musicbrainzBusy: true)
            )
            try await run.settled("the sheet to say it is busy") {
                try run.layerWords(in: sheet).contains(Self.busy)
            }
            let failure = BridgeError.Diagnostic(
                category: .config,
                detail: "Test failure"
            )
            run.handle.fakePeople.failArtistSearch(failure)
            try await run.settled("the failure to show") {
                sheet.attachedSheet != nil
            }
            try await run.closeAlert(
                saying: try #require(DisplayError(failure)).line
            )
            words = try run.layerWords(in: sheet)
            #expect(!words.contains(Self.busy), "the sheet shows \(words)")
        }
    }

    @Test("The Link sheet says MusicBrainz is busy while its link waits")
    func theLinkSheetSaysMusicBrainzIsBusyAsItLinks() async throws {
        try await PersonEditorFixture.open { run, editor in
            let sheet = try await run.openLinkSheet(over: editor)
            let link = try run.listedControl(named: "Link", in: sheet)
            run.app.line.hold(call: "linkPersonCatalogRecord")
            try run.press(link)
            try await run.settled("the link to be asked for") {
                !run.calls("linkPersonCatalogRecord").isEmpty
            }

            var over = try await run.overBudget(.personEditor(.showLinkBusy)) {
                run.handle.fakePeople.publishLinkWait(true)
            }
            var words = try run.layerWords(in: sheet)
            #expect(words.contains(Self.busy), "the sheet shows \(words)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            // Return starts no search beside the running link.
            try await run.focusField(of: sheet, named: "Name")
            try run.key(.return)

            over = try await run.overBudget(.personEditor(.hideLinkBusy)) {
                run.handle.fakePeople.publishLinkWait(false)
            }
            words = try run.layerWords(in: sheet)
            #expect(!words.contains(Self.busy), "the sheet shows \(words)")
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            run.app.line.release(call: "linkPersonCatalogRecord")
            try await run.settled("the sheet to close") {
                editor.attachedSheet == nil
            }
            #expect(
                run.calls("subscribeCatalogArtistSearch")
                    == ["musicBrainz, Artist"]
            )
        }
    }

    private static let fetching = "Fetching pictures from MusicBrainz…"

    private static let askingMusicBrainz = BridgeAskingSources.named(
        sources: [.musicBrainz]
    )

    private static func pictures(
        asking: BridgeAskingSources
    ) -> BridgePersonSourcePictures {
        BridgePersonSourcePictures(
            sections: [],
            asking: asking,
            unreachable: nil
        )
    }

    /// Menus whose one source is still asked.
    private nonisolated static func askingMenus(
        busy: Bool
    ) -> BridgePersonSourceMenus {
        let text = BridgeTextMenu(
            rows: [BridgeTextMenuRow(source: .musicBrainz, state: .asking)],
            unreachable: nil,
            musicbrainzBusy: busy,
            discogsPage: nil
        )
        return BridgePersonSourceMenus(
            name: text,
            bio: text,
            links: BridgeLinksMenu(
                rows: [],
                unreachable: nil,
                musicbrainzBusy: busy,
                discogsPage: nil
            )
        )
    }
}
