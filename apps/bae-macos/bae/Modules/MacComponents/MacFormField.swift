import BaeKit
import BaeKitViews
import SwiftUI

/// A labelled control in a sheet's form: the label above the control and an
/// optional note under it, all on the form's one left edge. A text field
/// inside it runs the form's width; any other control keeps its own width.
public struct MacFormField<Control: View>: View {
    @CountsBody(MacFormField.self)
    private var countsBody

    let label: LocalizedStringKey
    let note: Text?
    private let control: Control

    public init(
        _ label: LocalizedStringKey,
        note: Text? = nil,
        @ViewBuilder control: () -> Control
    ) {
        self.label = label
        self.note = note
        self.control = control()
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: ThemeSpace.inline) {
            Text(label)
                .themeText(.body)
                .foregroundStyle(Theme.textPrimary)
            control
                .accessibilityLabel(Text(label))
            if let note {
                note
                    .themeText(.detail)
                    .foregroundStyle(Theme.textSecondary)
                    .fixedSize(horizontal: false, vertical: true)
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }
}
