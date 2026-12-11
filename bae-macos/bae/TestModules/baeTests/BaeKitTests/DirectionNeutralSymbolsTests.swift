import Foundation
import Testing

@testable import baeTestSupport

/// Left-to-right assumptions in symbols and arrows: the views name
/// `chevron.forward`/`chevron.backward` (which SwiftUI mirrors), and the arrow
/// between two values is a catalog message right-to-left languages turn.
@Suite("Direction-neutral symbols")
struct DirectionNeutralSymbolsTests {
    @Test("no view names a left or right chevron")
    func noFixedDirectionChevrons() throws {
        let sources = try StringCatalog.appSources()
        #expect(!sources.isEmpty)
        for url in sources {
            let source = try String(contentsOf: url, encoding: .utf8)
            #expect(
                !source.contains("\"chevron.left\"")
                    && !source.contains("\"chevron.right\""),
                "\(url.lastPathComponent) names a fixed-direction chevron"
            )
        }
    }

    @Test("the arrow message points left in Arabic and Hebrew")
    func arrowMessageTurnsForRightToLeft() throws {
        let strings = try StringCatalog.strings()
        let entry = try #require(strings["%@ → %@"] as? [String: Any])
        let localizations = try #require(
            entry["localizations"] as? [String: [String: [String: String]]]
        )
        for locale in ["ar", "he"] {
            #expect(
                localizations[locale]?["stringUnit"]?["value"]
                    == "%1$@ ← %2$@"
            )
        }
        #expect(
            localizations["fr"]?["stringUnit"]?["value"] == "%1$@ → %2$@"
        )
    }
}
