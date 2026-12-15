import AppKit
import BaeKit
import SwiftUI

@testable import MacComponents
@testable import MacServices
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacThumbnailStrip` of a release's pictures from its four sources, on
    /// the first: with every catalog's list stored, and with none.
    public static let macThumbnailStripScenes: [ShotScene] = [
        thumbnailStrip(
            "mac.component.thumbnail-strip.first",
            groups: releaseStripFiles + [
                stripGroup("Cover Art Archive", ["Front", "Back"]),
                stripGroup("Discogs", ["Front", "Back", "Booklet"]),
            ]
        ),
        thumbnailStrip(
            "mac.component.thumbnail-strip.no-stored-list",
            groups: releaseStripFiles + [
                LightboxGroup(
                    title: "Cover Art Archive",
                    items: [],
                    waiting: true
                ),
                LightboxGroup(title: "Discogs", items: [], waiting: true),
            ]
        ),
    ]

    /// The release's own pictures: its image files and its embedded ones.
    private static var releaseStripFiles: [LightboxGroup<LightboxItem>] {
        [
            stripGroup(
                "Your files",
                ["front.jpg", "back.jpg", "booklet.jpg", "disc.jpg"]
            ),
            stripGroup("Embedded", ["Front", "Back"]),
        ]
    }

    /// The source named `title` and its pictures, each drawing the release's
    /// picture of what its name says it shows.
    private static func stripGroup(
        _ title: String,
        _ names: [String]
    ) -> LightboxGroup<LightboxItem> {
        LightboxGroup(
            title: title,
            items: names.map { name in
                let kind = ["back", "booklet", "disc"]
                    .first { name.lowercased().hasPrefix($0) }
                let art =
                    kind.map { "Low Tide Hours \($0)" } ?? "Low Tide Hours"
                return LightboxItem(
                    id: "\(title)/\(name)",
                    label: name,
                    image: .libraryImage(cover(art))
                )
            }
        )
    }

    private static func thumbnailStrip(
        _ id: String,
        groups: [LightboxGroup<LightboxItem>]
    ) -> ShotScene {
        component(id, width: 560, height: 90, images: coverStore()) {
            MacThumbnailStrip(
                groups: groups,
                current: groups[0].items[0].id,
                onSelect: { _ in },
                onClickBeside: {}
            ) { item in
                Artwork(
                    content: item.image,
                    contentMode: .fit,
                    pointSize: 2 * MacThumbnailStripLayout.thumbnailHeight,
                    cornerRadius: nil,
                    turn: item.id == groups[0].items[0].id
                        ? .focused : .visible,
                    pulsesWhileLoading: true
                )
            }
            // The board's strip sits at the top of its cell.
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
            .background(Theme.backdrop)
        }
    }
}
