import BaeKit
import SwiftUI

/// A dashed box with a word in it, drawn where a component's preview draws
/// `bae-preview-slot` for content the component does not own. It fills the
/// width it is given, as the preview's slot does. An `editable` slot draws
/// its word in a text field, for a scene that needs a field to take the
/// focus; the shots compare nothing inside a slot.
struct PreviewSlot: View {
    let label: String
    let isEditable: Bool

    init(_ label: String, editable: Bool = false) {
        self.label = label
        self.isEditable = editable
    }

    var body: some View {
        word
            .themeText(.body)
            .foregroundStyle(Theme.textSecondary)
            .padding(ThemeSpace.group)
            // The preview's slot has a 1 pt border that takes room, inside
            // its padding.
            .padding(1)
            .frame(maxWidth: .infinity, alignment: .leading)
            // The slot stands for content the component does not own, so
            // VoiceOver reads nothing in it, as the board's slot is read.
            .accessibilityHidden(true)
            .overlay {
                RoundedRectangle(cornerRadius: ThemeRadius.card)
                    .strokeBorder(
                        Theme.hairlineStrong,
                        style: StrokeStyle(lineWidth: 1, dash: [4, 3])
                    )
            }
    }

    @ViewBuilder
    private var word: some View {
        if isEditable {
            TextField(text: .constant(label)) { Text(verbatim: label) }
        }
        else {
            Text(verbatim: label)
        }
    }
}
