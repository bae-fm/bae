import BaeKit
import SwiftUI

@testable import baeViews

extension ShotScene {
    /// `IosLibraryRow`: two in a run, the hairline between them; with no
    /// art; set in as a part; with the missing-art tile; with trailing
    /// words; with a lead marker; with who played it; with its More menu;
    /// one that opens nothing; and lifted while a drag moves it, between two others.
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
        pictured("ios.component.library-row.lead") {
            row(lead: "9:41 PM")
        },
        pictured("ios.component.library-row.who") {
            row(who: BridgePersonRef(person: "Ana", name: "Ana", initials: "A", avatarVersion: "1"))
        },
        pictured("ios.component.library-row.menu") {
            row(menu: IosLibraryRowMenu(name: Text("Options for Low Tide Hours"), actions: []))
        },
        pictured("ios.component.library-row.still") {
            row(still: true)
        },
        pictured("ios.component.library-row.dragging") {
            VStack(spacing: 0) {
                row(first: true)
                row(first: false, dragging: true)
                row(first: false)
            }
        },
    ]

    private static func row(
        art: IosLibraryRowArt = .cover(picture("Low Tide Hours")),
        trailing: String? = nil,
        lead: String? = nil,
        who: BridgePersonRef? = nil,
        part: Bool = false,
        first: Bool = true,
        menu: IosLibraryRowMenu? = nil,
        dragging: Bool = false,
        still: Bool = false
    ) -> IosLibraryRow {
        IosLibraryRow(
            title: "Low Tide Hours",
            subtitle: "Mara Quill",
            trailing: trailing,
            art: art,
            lead: lead,
            who: who,
            part: part,
            first: first,
            menu: menu,
            dragging: dragging,
            action: still ? nil : {}
        )
    }
}
