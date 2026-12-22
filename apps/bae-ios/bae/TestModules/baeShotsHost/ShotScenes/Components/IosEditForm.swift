import BaeKit
import BaeKitServices
import SwiftUI

@testable import IosComponents
@testable import ShotScenes
@testable import ShotsHarness

extension ShotScene {
    /// `IosEditBody`, the editor's fields: a name, the language control and a
    /// bio, as wide as the screen.
    static let iosEditBodyScenes: [ShotScene] = [
        component("ios.component.edit-body.fields") {
            IosEditBody {
                IosSourceField(
                    label: Text("Name"),
                    value: "Juno Vale",
                    source: .discogs,
                    menu: { nil },
                    none: PersonField.name.none,
                    offline: PersonField.name.offline,
                    isOpen: .constant(false)
                )
                IosEditSection(language: { languageControl })
                IosSourceField(
                    label: Text("Bio"),
                    value:
                        "Juno Vale is a singer and pianist who writes slow, close songs for voice and piano.",
                    source: .wikipedia,
                    menu: { nil },
                    none: PersonField.bio.none,
                    offline: PersonField.bio.offline,
                    isOpen: .constant(false)
                )
            }
        }
    ]
}
