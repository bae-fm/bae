import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import LibraryBrowse
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacOtherNames`, one shot for each row of its preview.
    public static let macOtherNamesScenes: [ShotScene] = [
        otherNames("mac.component.other-names.none-yet", height: 50),
        otherNames(
            "mac.component.other-names.two-names",
            names: ["M. Quill", "Mara Q."],
            height: 120
        ),
        otherNames(
            "mac.component.other-names.typed",
            names: ["M. Quill"],
            typed: "Mara Q.",
            height: 90
        ),
    ]

    /// The names' fields, with `typed` in the field that adds a name.
    private static func otherNames(
        _ id: String,
        names: [String] = [],
        typed: String = "",
        height: CGFloat
    ) -> ShotScene {
        component(id, width: 842, height: height) {
            MacOtherNames(
                names: names.map { BridgeOtherName(key: $0, name: $0) },
                draft: PersonEditDraft(),
                typed: typed
            )
            .frame(width: 480)
        }
    }
}
