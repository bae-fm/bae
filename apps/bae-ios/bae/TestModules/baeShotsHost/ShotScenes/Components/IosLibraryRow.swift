import BaeKit
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosLibraryRow`: two in a run; with no
    /// art; set in as a part; with the missing-art tile; for an album the
    /// library lacks; with a person's round picture; with trailing words; with
    /// its title in the accent; and one that opens nothing.
    static let iosLibraryRowScenes: [ShotScene] = [
        pictured("ios.component.library-row.default") {
            VStack(spacing: 0) {
                row()
                row()
            }
        },
        pictured("ios.component.library-row.no-cover") {
            row(art: IosLibraryRowArt.none)
        },
        pictured("ios.component.library-row.part") {
            row(part: true)
        },
        pictured("ios.component.library-row.missing-cover") {
            row(art: .cover(nil))
        },
        pictured("ios.component.library-row.not-in-the-library") {
            row(notInLibrary: true)
        },
        pictured("ios.component.library-row.person") {
            row(art: .picture(picture("Low Tide Hours")))
        },
        pictured("ios.component.library-row.trailing") {
            row(trailing: "5:03")
        },
        pictured("ios.component.library-row.accent") {
            row(accent: true)
        },
        pictured("ios.component.library-row.still") {
            row(still: true)
        },
    ]

    private static func row(
        art: IosLibraryRowArt = .cover(picture("Low Tide Hours")),
        trailing: String? = nil,
        part: Bool = false,
        accent: Bool = false,
        notInLibrary: Bool = false,
        still: Bool = false
    ) -> IosLibraryRow {
        IosLibraryRow(
            title: "Low Tide Hours",
            subtitle: "Mara Quill",
            trailing: trailing,
            art: art,
            part: part,
            accent: accent,
            notInLibrary: notInLibrary,
            action: still ? nil : {}
        )
    }
}
