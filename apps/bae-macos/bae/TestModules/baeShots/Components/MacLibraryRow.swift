import BaeKit
import SwiftUI

@testable import LibraryKit
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacLibraryRow`'s states: a search album, an artist at rest,
    /// hovered, selected and loading, on a page, and a credit.
    public static let macLibraryRowScenes: [ShotScene] = [
        libraryRow(
            "mac.component.library-row.search-album",
            title: "Low Tide Hours",
            subtitle: "Mara Quill (1992)",
            art: "Low Tide Hours"
        ),
        libraryRow(
            "mac.component.library-row.hover",
            title: "Mara Quill",
            subtitle: "3 albums",
            art: "Mara Quill",
            hover: true
        ),
        libraryRow(
            "mac.component.library-row.artist",
            title: "Mara Quill",
            subtitle: "12 albums",
            art: "Mara Quill"
        ),
        libraryRow(
            "mac.component.library-row.selected",
            title: "Odile Fen",
            subtitle: "3 albums",
            art: "Odile Fen",
            selected: true
        ),
        libraryRow(
            "mac.component.library-row.loading",
            loading: true
        ),
        libraryRow(
            "mac.component.library-row.on-a-page-work",
            title: "Low Tide Suite",
            subtitle: "Ada Lindqvist",
            art: "Blue Room Sessions",
            bleed: true
        ),
        libraryRow(
            "mac.component.library-row.on-a-page-part",
            title: "II. Slack Water",
            subtitle: "Ada Lindqvist",
            art: "Blue Room Sessions",
            bleed: true,
            part: true
        ),
        libraryRow(
            "mac.component.library-row.on-a-page-hover",
            title: "Harbor Waltz",
            subtitle: "Ada Lindqvist",
            art: "Glass Harbor",
            hover: true,
            bleed: true
        ),
        libraryRow(
            "mac.component.library-row.no-picture",
            title: "Elin Sand",
            subtitle: "Second violin"
        ),
        libraryRow(
            "mac.component.library-row.on-a-page-no-picture",
            title: "Elin Sand",
            subtitle: "Second violin",
            bleed: true
        ),
        libraryRow(
            "mac.component.library-row.chip-after-the-name",
            title: "Juno Vale",
            chip: "New",
            removes: true
        ),
        libraryRow(
            "mac.component.library-row.ending-in-a-chevron",
            title: "Mara Quill",
            subtitle: "Also known as Mara Quil",
            art: "Mara Quill",
            chevron: true
        ),
        libraryRow(
            "mac.component.library-row.ending-in-a-remove-button",
            title: "Mara Quill",
            art: "Mara Quill",
            removes: true
        ),
        libraryRow(
            "mac.component.library-row.credit",
            title: "Paper Lanterns",
            subtitle: "Arranger",
            credit: true
        ),
        libraryRow(
            "mac.component.library-row.dropping",
            title: "Low Tide Hours",
            subtitle: "Mara Quill (1992)",
            art: "Low Tide Hours",
            dropping: true
        ),
    ]

    /// One state of `MacLibraryRow`, across the preview's wide cell. A row
    /// that opens something, such as one ending in a chevron, sits in the
    /// button `MacLibraryRowButton` puts it in, with `hover` given rather
    /// than read from the pointer; a credit opens nothing and stands alone,
    /// and so does a row ending in a remove button, the only row with a
    /// chip.
    private static func libraryRow(
        _ id: String,
        title: String? = nil,
        subtitle: String? = nil,
        art: String? = nil,
        hover: Bool = false,
        selected: Bool = false,
        dropping: Bool = false,
        loading: Bool = false,
        bleed: Bool = false,
        credit: Bool = false,
        part: Bool = false,
        chip: String? = nil,
        chevron: Bool = false,
        removes: Bool = false
    ) -> ShotScene {
        component(id, width: 842, height: 76, images: coverStore()) {
            let picture = art.map {
                BridgeImageRef(id: $0, version: "1", imageType: .cover)
            }
            Group {
                if removes {
                    MacLibraryRow(
                        picture: picture,
                        title: title,
                        subtitle: subtitle,
                        chip: chip,
                        remove: {}
                    )
                }
                else if credit {
                    MacLibraryRow(
                        picture: picture,
                        title: title,
                        subtitle: subtitle,
                        credit: true
                    )
                }
                else {
                    MacLibraryRowButton(
                        picture: picture,
                        title: title,
                        subtitle: subtitle,
                        chevron: chevron,
                        selected: selected,
                        dropping: dropping,
                        loading: loading,
                        bleed: bleed,
                        part: part,
                        showsHover: hover
                    ) {}
                }
            }
            .frame(width: 842, alignment: .leading)
        }
    }
}
