import BaeKit
import BaeKitViews
import SwiftUI

/// One row of a `FieldColumn`: the label, then the field, with the note
/// under it that starts where the field's text starts.
public struct MacTextField<Field: View>: View {
    @CountsBody(MacTextField.self)
    private var countsBody

    let label: LocalizedStringKey
    let note: LocalizedStringKey?
    /// What is wrong with the field, shown as given, which replaces the note.
    let error: String?
    /// The field takes no typing. The label dims with the field, whether this
    /// or a view around the row turns it off.
    let off: Bool
    /// The label only names the field to assistive technology, and the field
    /// takes the label's column too, as the board draws a field whose label
    /// is its placeholder.
    let labelHidden: Bool
    private let field: Field
    @Environment(\.fieldLabelWidth)
    private var labelWidth
    @Environment(\.isEnabled)
    private var isEnabled

    public init(
        _ label: LocalizedStringKey,
        note: LocalizedStringKey? = nil,
        error: String? = nil,
        off: Bool = false,
        labelHidden: Bool = false,
        @ViewBuilder field: () -> Field
    ) {
        self.label = label
        self.note = note
        self.error = error
        self.off = off
        self.labelHidden = labelHidden
        self.field = field()
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        GridRow(alignment: .fieldLine) {
            if !labelHidden {
                Text(label)
                    .frame(width: labelWidth, alignment: .trailing)
                    .opacity(off || !isEnabled ? ThemeOpacity.off : 1)
                    .gridColumnAlignment(.trailing)
            }
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                field
                    .accessibilityLabel(Text(label))
                    .disabled(off)
                    // The row aligns by the field's middle, which its frame
                    // gives, so no guide inside the field or its note is
                    // asked for each time a sheet sizes the column.
                    .stoppingAlignmentQuestions()
                    .alignmentGuide(.fieldLine) { $0[VerticalAlignment.center] }
                if let error {
                    FieldNote(error: error)
                        .stoppingAlignmentQuestions()
                }
                else if let note {
                    FieldNote(note)
                        .stoppingAlignmentQuestions()
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            .gridCellColumns(labelHidden ? 2 : 1)
        }
    }
}

extension VerticalAlignment {
    private enum FieldLine: AlignmentID {
        static func defaultValue(in context: ViewDimensions) -> CGFloat {
            context[VerticalAlignment.center]
        }
    }

    /// The middle of a field's own line, which its label sits on, whatever
    /// the field's height and the note under it.
    static let fieldLine = VerticalAlignment(FieldLine.self)
}
