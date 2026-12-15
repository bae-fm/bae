import BaeKit
import SwiftUI

extension AttributedString {
    /// A restore code in its groups of four with 4 points more after each
    /// space, as the boards' word spacing sets the groups apart.
    public init(restoreCodeGroups code: String) {
        var spaced = AttributedString(code)
        var index = spaced.startIndex
        while index < spaced.endIndex {
            let next = spaced.index(afterCharacter: index)
            if spaced[index..<next].characters.first == " " {
                spaced[index..<next].kern = 4
            }
            index = next
        }
        self = spaced
    }
}
