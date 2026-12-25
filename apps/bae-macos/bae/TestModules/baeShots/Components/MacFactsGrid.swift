import BaeKit
import SwiftUI

@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacFactsGrid`: a file's facts, fewer facts, a value that wraps, and
    /// a file's facts in the wide look.
    public static var macFactsGridScenes: [ShotScene] {
        [
            component(
                "mac.component.facts-grid.file-facts",
                width: 580,
                height: 110
            ) {
                MacFactsGrid {
                    MacFact("Folder") {
                        Text(verbatim: "Mara Quill/Low Tide Hours")
                    }
                    MacFact("Kind") { Text(verbatim: "Audio") }
                    MacFact("Format") { Text(verbatim: "FLAC 16/44.1") }
                    MacFact("Size") {
                        Text(verbatim: "34.1 MB").monospacedDigit()
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            },
            component(
                "mac.component.facts-grid.some-facts",
                width: 580,
                height: 70
            ) {
                MacFactsGrid {
                    MacFact("Kind") { Text(verbatim: "Rip log") }
                    MacFact("Size") { Text(verbatim: "6 KB").monospacedDigit() }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            },
            component(
                "mac.component.facts-grid.long-value",
                width: 580,
                height: 100
            ) {
                MacFactsGrid {
                    MacFact("Folder") {
                        Text(
                            verbatim:
                                "The Cold Assassins/Songs for the Cold Assassins, Recorded Live at the Harbor Hall/Disc 2"
                        )
                    }
                    MacFact("Size") {
                        Text(verbatim: "98.4 MB").monospacedDigit()
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            },
            component("mac.component.facts-grid.wide", width: 580, height: 110)
            {
                MacFactsGrid(wide: true) {
                    MacFact("Folder") {
                        Text(verbatim: "Mara Quill/Low Tide Hours")
                    }
                    MacFact("Kind") { Text(verbatim: "Audio") }
                    MacFact("Format") { Text(verbatim: "FLAC 16/44.1") }
                    MacFact("Size") {
                        Text(verbatim: "34.1 MB").monospacedDigit()
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
            },
        ]
    }
}
