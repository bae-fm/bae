import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

@testable import LibraryKit
@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacPickList`, one shot for each row of its preview.
    public static let macPickListScenes: [ShotScene] = [
        pickList(
            "mac.component.pick-list.picked-and-search",
            height: 330,
            picked: ["Mara Quill"]
        ),
        pickList(
            "mac.component.pick-list.suggested",
            height: 480,
            picked: ["Juno Vale"],
            pickedIsNew: true,
            suggested: true
        ),
        pickList(
            "mac.component.pick-list.searching",
            height: 560,
            picked: ["Mara Quill"],
            query: "Mara",
            found: ["Mara Quill", "Mara Quill Quartet"],
            add: "Add “Mara” as a new one"
        ),
        pickList(
            "mac.component.pick-list.loading-and-a-note",
            height: 560,
            picked: ["Mara Quill"],
            query: "Mara",
            found: ["Mara Quill"],
            loading: true,
            note: "bae cannot reach Discogs.",
            add: "Add “Mara” as a new one"
        ),
    ]

    /// The list in its popover, hanging from the middle of the preview's 140
    /// point control. `pickedIsNew` draws the picked rows with the New chip
    /// and no picture, and `suggested` draws Juno Vale's two suggestions, the
    /// second with no picture.
    private static func pickList(
        _ id: String,
        height: CGFloat,
        picked: [String],
        pickedIsNew: Bool = false,
        suggested: Bool = false,
        query: String = "",
        found: [String] = [],
        loading: Bool = false,
        note: String? = nil,
        add: String? = nil
    ) -> ShotScene {
        let gap: CGFloat = 8
        let width = MacPickList<EmptyView, EmptyView, EmptyView>.width
        return component(
            id,
            width: 842,
            height: height,
            images: coverStore()
        ) {
            VStack(spacing: 0) {
                Color.clear.frame(width: 140, height: 22)
                MacPopoverInPlace(arrowSide: .top, arrowOffset: width / 2) {
                    MacPickList(
                        query: .constant(query),
                        placeholder: "Find a thing, or type a new name",
                        fieldLabel: "Thing",
                        note: note,
                        add: add,
                        onAdd: {}
                    ) {
                        ForEach(picked, id: \.self) { name in
                            MacLibraryRow(
                                picture: pickedIsNew ? nil : cover(name),
                                title: name,
                                chip: pickedIsNew ? "New" : nil,
                                remove: {}
                            )
                        }
                    } suggested: {
                        if suggested {
                            MacSearchSection("Suggested")
                            suggestedRow(cover("Juno Vale"))
                            suggestedRow(nil)
                        }
                    } found: {
                        ForEach(found, id: \.self) { name in
                            MacLibraryRowButton(
                                picture: cover(name),
                                title: name,
                                chevron: true,
                                action: {}
                            )
                        }
                        if loading {
                            MacLibraryRowButton(loading: true, action: {})
                        }
                    }
                }
                .padding(
                    .top,
                    gap - MacPopoverMetrics.arrowLength
                        - MacPopoverMetrics.shadowRoom
                )
            }
            .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        }
    }

    private static func suggestedRow(_ picture: BridgeImageRef?) -> some View {
        MacLibraryRowButton(
            picture: picture,
            title: "Juno Vale",
            chevron: true,
            action: {}
        )
    }
}
