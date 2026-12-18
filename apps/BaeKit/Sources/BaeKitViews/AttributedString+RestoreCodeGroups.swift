import BaeKit
import SwiftUI

extension AttributedString {
    /// A restore code in its groups of four with 4 points more after each
    /// group, as the boards' word spacing sets the groups apart.
    public init(restoreCodeGroups code: String) {
        var spaced = AttributedString(code)
        var index = spaced.startIndex
        while index < spaced.endIndex {
            let next = spaced.index(afterCharacter: index)
            // The kern is on each group's last character, not on the space:
            // the text's measured height then counts it, and a wrapped code
            // keeps its last line.
            if next < spaced.endIndex, spaced.characters[next] == " " {
                spaced[index..<next].kern = 4
            }
            index = next
        }
        self = spaced
    }
}
