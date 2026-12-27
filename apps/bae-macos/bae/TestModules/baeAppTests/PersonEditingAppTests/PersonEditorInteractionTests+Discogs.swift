import AppKit
import BaeKit
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §2.3, *Editing a person*, and §2.5, *Discogs' data notice*: the notice
/// follows the fields while one shows a value from Discogs, ends a menu that
/// shows one, and stands under Discogs' matches in the Link sheet.
extension PersonEditorInteractionTests {
    private static let recordPage = "https://www.discogs.com/artist/284731"

    @Test("The notice after the fields opens the person's Discogs page")
    func theFieldsNoticeOpensTheRecordPage() async throws {
        let page = try #require(URL(string: Self.recordPage))
        try await PersonEditorFixture.open(
            text: .init(nameSource: .discogs, discogsPage: page)
        ) { run, editor in
            try await run.settled("the editor to show the notice") {
                try run.layerWords(in: editor)
                    .contains(bridgeDiscogsDataNotice())
            }
            let node = try #require(
                try AccessibilityTree.layerNodes(in: editor)
                    .first { $0.names.contains(bridgeDiscogsDataNotice()) }
            )
            try await run.interact(
                .personEditor(.openFieldsDiscogsNotice)
            ) {
                try run.press(LayerControl(window: editor, node: node))
            } check: {
                #expect(run.openedLinks.addresses == [page])
                #expect(editor.isVisible)
            }
        }
    }

    @Test("A picked Discogs bio brings the notice, which its menu has too")
    func aPickedDiscogsBioBringsTheNotice() async throws {
        let page = try #require(URL(string: Self.recordPage))
        @Sendable
        func menus(_: String?) -> BridgePersonSourceMenus {
            PersonEditorFixture.sourceMenus(
                bio: [(.discogs, "A bio from Discogs.")],
                discogsPage: page
            )
        }
        try await PersonEditorFixture.open(
            menus: menus,
            text: .init(nameSource: nil, discogsPage: page)
        ) { run, editor in
            #expect(
                try !run.layerWords(in: editor)
                    .contains(bridgeDiscogsDataNotice())
            )
            try run.press(try run.popUp(showing: "Wikipedia", in: editor))
            try await run.settled("the menu to end with the notice") {
                OpenMenu.line(bridgeDiscogsDataNotice()) != nil
            }
            let over = try await run.overBudget(
                .personEditor(.openMenuDiscogsNotice),
                settling: "the menu's notice to open its page",
                until: {
                    OpenMenu.lines() == nil
                        && run.openedLinks.addresses == [page]
                }
            ) {
                try OpenMenu.press(bridgeDiscogsDataNotice())
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

            try run.press(try run.popUp(showing: "Wikipedia", in: editor))
            try await run.settled("the menu to list the sources") {
                OpenMenu.line("Discogs") != nil
            }
            try OpenMenu.press("Discogs")
            try await run.settled("the notice to follow the fields") {
                try run.layerWords(in: editor)
                    .contains(bridgeDiscogsDataNotice())
            }
        }
    }

    @Test("Fields with no Discogs page show no notice")
    func fieldsWithNoDiscogsPageHaveNoNotice() async throws {
        try await PersonEditorFixture.open { run, editor in
            let words = try run.layerWords(in: editor)
            #expect(words.contains("An English bio."), "\(words)")
            #expect(!words.contains(bridgeDiscogsDataNotice()), "\(words)")
        }
    }

    @Test("The notice under Discogs' matches opens its search page")
    func theLinkSheetsNoticeOpensTheSearchPage() async throws {
        let page = try #require(
            URL(string: "https://www.discogs.com/search/?q=Artist&type=artist")
        )
        try await PersonEditorFixture.open(searchPage: page) { run, editor in
            let link = try await run.layerControl(
                containing: "Link MusicBrainz",
                "the editor's Link MusicBrainz…"
            )
            try run.press(link)
            try await run.settled("the sheet to list the matches") {
                try editor.attachedSheet.map {
                    try run.layerWords(in: $0)
                        .contains(bridgeDiscogsDataNotice())
                } ?? false
            }
            let sheet = try #require(editor.attachedSheet)
            let notice = try #require(
                try AccessibilityTree.layerNodes(in: sheet)
                    .first { $0.names.contains(bridgeDiscogsDataNotice()) }
            )
            try await run.interact(.personEditor(.openLinkDiscogsNotice)) {
                try run.press(LayerControl(window: sheet, node: notice))
            } check: {
                #expect(run.openedLinks.addresses == [page])
                #expect(editor.attachedSheet === sheet)
            }
        }
    }
}
