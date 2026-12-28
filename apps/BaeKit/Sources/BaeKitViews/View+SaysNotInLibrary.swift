import BaeKit
import SwiftUI

extension View {
    /// Names a row or tile for an album or work the library lacks by its
    /// words with *Not in your library* after them, for VoiceOver.
    @ViewBuilder
    public func saysNotInLibrary(
        _ isNotInLibrary: Bool,
        after words: [String?]
    ) -> some View {
        if isNotInLibrary {
            accessibilityLabel(
                (words + [String.notInLibrary])
                    .compactMap { $0 }
                    .filter { !$0.isEmpty }
                    .commaLine
            )
        }
        else {
            self
        }
    }
}
