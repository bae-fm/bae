import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosOtherNames`: with no name yet, with two names, and with a name
    /// typed in the field that adds one.
    static var iosOtherNamesScenes: [ShotScene] {
        [
            component("ios.component.other-names.none-yet") {
                otherNames([])
            },
            component("ios.component.other-names.two-names") {
                otherNames(["M. Quill", "Mara Q."])
            },
            component("ios.component.other-names.typed") {
                otherNames(["M. Quill"], typed: "Mara Q.")
            },
        ]
    }

    private static func otherNames(_ names: [String], typed: String = "") -> some View {
        IosOtherNames(
            names: names.map { name in
                IosOtherNames.Name(id: name, text: .constant(name), remove: {})
            },
            typed: .constant(typed),
            add: {}
        )
    }
}
