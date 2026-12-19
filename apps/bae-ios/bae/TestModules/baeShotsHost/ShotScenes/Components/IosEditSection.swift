import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosEditSection`: a section's label, and the language control that
    /// switches the fields.
    static let iosEditSectionScenes: [ShotScene] = [
        component("ios.component.edit-section.section") {
            IosEditSection(Text("Linked to"))
        },
        component("ios.component.edit-section.language") {
            IosEditSection(language: { languageControl })
                .padding(.horizontal, 24)
        },
    ]

    /// The language control of the editors: English chosen of two languages.
    static var languageControl: some View {
        IosSegmentedControl(
            Text("Language"),
            options: ["English", "Svenska"],
            selection: "English",
            onSelect: { _ in },
            wide: true
        ) { Text($0) }
    }
}
