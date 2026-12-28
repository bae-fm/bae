import BaeKit
import BaeKitStore
import Foundation
import Testing

@testable import bae

/// The words of the card of library search.
@Suite("Search card")
struct MacSearchCardTests {
    @Test(
        "A found album sets its year off as its language does",
        arguments: [
            ("en_US", "Mara Quill (1990)"),
            ("ja_JP", "Mara Quill（1990）"),
        ]
    )
    func aFoundAlbumSetsItsYearOffAsItsLanguageDoes(
        identifier: String,
        line: String
    ) {
        let album = AlbumSearchResult(
            bridge: BridgeAlbumSearchResult(
                id: "album-low-tide-hours",
                title: "Low Tide Hours",
                year: 1990,
                artistLine: .named("Mara Quill"),
                cover: nil
            )
        )

        #expect(album.subtitle(locale: Locale(identifier: identifier)) == line)
    }

    @Test("A found album writes its year in the locale's digits")
    func aFoundAlbumWritesItsYearInTheLocalesDigits() {
        let album = AlbumSearchResult(
            bridge: BridgeAlbumSearchResult(
                id: "album-low-tide-hours",
                title: "Low Tide Hours",
                year: 1990,
                artistLine: .named("Mara Quill"),
                cover: nil
            )
        )

        #expect(
            album.subtitle(locale: Locale(identifier: "fa"))
                == "Mara Quill (۱۹۹۰)"
        )
    }
}
