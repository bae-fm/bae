import AppKit
import BaeKit
import SwiftUI

@testable import LibraryBrowse
@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacEditSection`, one shot for each row of its preview.
    public static let macEditSectionScenes: [ShotScene] = [
        component("mac.component.edit-section.section", height: 40) {
            MacEditSection("Linked to")
        },
        component("mac.component.edit-section.language", height: 50) {
            MacEditSection(title: nil) { previewLanguageControl }
        },
    ]

    /// The editor's language control with English shown.
    static var previewLanguageControl: some View {
        MacSegmentedControl(
            selection: .constant("en"),
            options: [
                (tag: "en", label: "English"), (tag: "sv", label: "Svenska"),
            ]
        )
        .accessibilityLabel(Text("Language"))
    }
}
