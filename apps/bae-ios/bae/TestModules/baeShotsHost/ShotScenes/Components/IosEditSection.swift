import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosEditSection`: a section's label in the editor's body, and the
    /// language control that switches the fields.
    static let iosEditSectionScenes: [ShotScene] = [
        // A label sits in the editor's body, which spaces it from the
        // section under it.
        component("ios.component.edit-section.section") {
            IosEditForm {
                IosEditSection(Text("Linked to"))
            }
        },
        component("ios.component.edit-section.language") {
            IosEditSection(language: { languageControl })
        },
    ]

    /// The language control of the editors: English chosen of two languages,
    /// each segment as wide as its name, as the editor draws it.
    static var languageControl: some View {
        IosSegmentedControl(
            Text("Language"),
            options: ["English", "Svenska"],
            selection: "English",
            onSelect: { _ in }
        ) { Text($0) }
    }
}
