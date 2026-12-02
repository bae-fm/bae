import BaeKit
import SwiftUI

extension BridgeReleaseFact {
    /// What the fact is, as Details labels it.
    var label: LocalizedStringKey {
        switch self {
        case .label: "Label"
        case .catalogNumber: "Catalog number"
        case .country: "Country"
        case .released: "Released"
        case .medium: "Medium"
        case .length: "Length"
        case .audio: "Audio"
        }
    }

    /// The fact's value in the viewer's language.
    var text: String {
        switch self {
        case .label(let line), .catalogNumber(let line), .country(let line),
            .medium(let line):
            line.text
        case .released(let year): PressingText.year(year)
        case .length(let duration): duration.text
        case .audio(let audio): audio.text
        }
    }
}
