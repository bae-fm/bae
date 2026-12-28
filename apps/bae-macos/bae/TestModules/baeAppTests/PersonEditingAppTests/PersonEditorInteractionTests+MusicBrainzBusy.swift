import AppKit
import BaeKit
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport

/// Spec, §2.3, *Editing a person* and *A person's pictures*: while a busy
/// MusicBrainz keeps the sources waiting, an open source menu and the pictures
/// sheet say so.
extension PersonEditorInteractionTests {
    private static let busy = "MusicBrainz is busy. Waiting…"

    @Test("A source menu says MusicBrainz is busy while its sources ask")
    func aSourceMenuSaysMusicBrainzIsBusy() async throws {
        @Sendable
        func menus(_: String?) -> BridgePersonSourceMenus {
            let text = BridgeTextMenu(
                rows: [
                    BridgeTextMenuRow(source: .musicBrainz, state: .asking)
                ],
                unreachable: nil,
                musicbrainzBusy: true,
                discogsPage: nil
            )
            return BridgePersonSourceMenus(
                name: text,
                bio: text,
                links: BridgeLinksMenu(
                    rows: [],
                    unreachable: nil,
                    musicbrainzBusy: true,
                    discogsPage: nil
                )
            )
        }
        try await PersonEditorFixture.open(menus: menus) { run, editor in
            try run.press(try run.popUp(showing: "Wikipedia", in: editor))
            try await run.settled("the menu to say MusicBrainz is busy") {
                OpenMenu.line(Self.busy) != nil
            }
            #expect(OpenMenu.line("MusicBrainz") != nil)
            try HostedMenus.close()
        }
    }

    @Test("The pictures sheet says MusicBrainz is busy in the fetching line")
    func thePicturesSheetSaysMusicBrainzIsBusy() async throws {
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            artistSources: BridgePersonSourcePictures(
                sections: [],
                asking: [.commons],
                unreachable: nil,
                musicbrainzBusy: true
            )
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
                _ = try await run.layerElement(Self.busy)
                let pictures = try #require(editor.attachedSheet)
                let words = try run.layerWords(in: pictures)
                #expect(
                    !words.contains { $0.hasPrefix("Fetching pictures") },
                    "the pictures show \(words)"
                )
            }
        }
    }
}
