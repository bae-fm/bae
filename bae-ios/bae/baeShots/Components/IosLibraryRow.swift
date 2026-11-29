import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosLibraryRow`: two in a run, the hairline between them; with no
    /// art; set in as a part; with the missing-art tile; and with trailing
    /// words.
    static let iosLibraryRowScenes: [ShotScene] = [
        pictured("ios.component.library-row.default") {
            VStack(spacing: 0) {
                row(first: true)
                row(first: false)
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
        pictured("ios.component.library-row.trailing") {
            row(trailing: "5:03")
        },
    ]

    private static func row(
        art: IosLibraryRowArt = .cover(picture("Low Tide Hours")),
        trailing: String? = nil,
        part: Bool = false,
        first: Bool = true
    ) -> IosLibraryRow {
        IosLibraryRow(
            title: "Low Tide Hours",
            subtitle: "Mara Quill",
            trailing: trailing,
            art: art,
            part: part,
            first: first
        ) {}
    }
}
