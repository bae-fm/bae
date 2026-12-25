import BaeKit
import SwiftUI

extension View {
    /// Lets the person select the words this view shows, `words`, which read
    /// to VoiceOver as one text: a selectable `Text` draws a second text of
    /// the same words inside its own.
    public func selectableAsOneText(_ words: String) -> some View {
        textSelection(.enabled)
            .accessibilityRepresentation { Text(verbatim: words) }
    }
}
