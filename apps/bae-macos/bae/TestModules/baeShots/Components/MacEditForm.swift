import AppKit
import BaeKit
import BaeKitServices
import SwiftUI

@testable import LibraryBrowse
@testable import MacComponents
@testable import ShotStaging
@testable import ShotsHarness

extension ShotScene {
    /// `MacEditForm`: the name, the language control and the bio.
    public static var macEditFormScenes: [ShotScene] {
        [
            component(
                "mac.component.edit-form.fields",
                width: 842,
                height: 220
            ) {
                MacEditForm {
                    previewSourceField(.name, "Juno Vale", .discogs)
                    MacEditSection(title: nil) { previewLanguageControl }
                    previewSourceField(
                        .bio,
                        "Juno Vale is a singer and pianist.",
                        .wikipedia
                    )
                }
                .frame(width: 700)
            }
        ]
    }

    /// `field` holding `value` from `source`, its menu closed.
    private static func previewSourceField(
        _ field: PersonField,
        _ value: String,
        _ source: BridgePersonSource
    ) -> some View {
        MacSourceField(
            field: field,
            value: value,
            popUp: MacSourceFieldMenu(
                field: field,
                checked: source,
                model: nil,
                isOpen: .constant(false)
            )
        )
    }
}
