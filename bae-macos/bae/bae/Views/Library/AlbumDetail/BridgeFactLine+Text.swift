import BaeKit
import SwiftUI

extension BridgeFactLine {
    /// The line's parts in the viewer's language, joined with the separator
    /// core named.
    var text: String {
        terms.map(\.text).joined(separator: separator.text)
    }
}
