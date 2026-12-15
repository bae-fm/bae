import BaeKit
import BaeKitViews
import SwiftUI

/// A box of labelled field rows on the sheet: the design's box, with a
/// `FieldBoxDivider` between rows.
public struct FieldBox<Rows: View>: View {
    @CountsBody(FieldBox.self)
    private var countsBody

    @ViewBuilder
    let rows: Rows

    public init(
        @ViewBuilder rows: () -> Rows
    ) {
        self.rows = rows()
    }

    public var body: some View {
        VStack(spacing: 0) {
            rows
        }
        .card()
        .countsLayout(countsBody)
    }
}

/// The line between two rows of a `FieldBox`, inset to the rows' text.
public struct FieldBoxDivider: View {

    public init() {}
    @CountsBody(FieldBoxDivider.self)
    private var countsBody

    public var body: some View {
        Divider()
            .padding(.horizontal, ThemeSpace.group)
            .opacity(0.6)
            .countsLayout(countsBody)
    }
}

/// One row of a `FieldBox`: its label in a column `labelWidth` wide with the
/// text at its leading edge, then the field and, under the field, the note.
public struct FieldBoxRow<Field: View>: View {
    @CountsBody(FieldBoxRow.self)
    private var countsBody

    let label: LocalizedStringKey
    let labelWidth: CGFloat
    let note: LocalizedStringKey?
    private let field: Field

    public init(
        _ label: LocalizedStringKey,
        labelWidth: CGFloat,
        note: LocalizedStringKey? = nil,
        @ViewBuilder field: () -> Field
    ) {
        self.label = label
        self.labelWidth = labelWidth
        self.note = note
        self.field = field()
    }

    public var body: some View {
        HStack(alignment: .top, spacing: ThemeSpace.group) {
            Text(label)
                .frame(width: labelWidth, alignment: .leading)
                .padding(.top, ThemeSpace.related)
            VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                field
                if let note {
                    FieldNote(note)
                }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
        .padding(.horizontal, ThemeSpace.group)
        .padding(.vertical, ThemeSpace.compact)
        .frame(minHeight: 40, alignment: .top)
        .countsLayout(countsBody)
    }
}

/// The line under a field: what the field is for, 11.5 over 14, in a colour
/// between secondary and tertiary text, starting where the field's text does.
/// An error line says what is wrong with the field, in the danger colour.
struct FieldNote: View {
    @CountsBody(FieldNote.self)
    private var countsBody

    private let text: Text
    private let isError: Bool

    init(_ text: LocalizedStringKey) {
        self.text = Text(text)
        isError = false
    }

    /// An error line says what the failure said, so it is shown as given:
    /// a key would read its markdown and format specifiers.
    init(error: String) {
        text = Text(verbatim: error)
        isError = true
    }

    var body: some View {
        line
            .padding(.leading, ThemeSpace.fieldInset)
            .fixedSize(horizontal: false, vertical: true)
            .countsLayout(countsBody)
    }

    @ViewBuilder
    private var line: some View {
        if isError {
            text
                .themeText(.detail)
                .foregroundStyle(Theme.danger)
        }
        else {
            text.fieldNote()
        }
    }
}
