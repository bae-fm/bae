import BaeKit
import BaeKitServices
import SwiftUI

extension PersonField {
    /// The field's label in the editor.
    var label: LocalizedStringKey {
        switch self {
        case .name: "Name"
        case .bio: "Bio"
        case .links: "Links"
        }
    }
}
