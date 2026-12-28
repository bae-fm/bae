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
/// MusicBrainz keeps the sources waiting, an open source menu and the pictures
/// sheet say so.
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
