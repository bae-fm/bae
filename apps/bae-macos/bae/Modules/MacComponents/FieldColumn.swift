import BaeKit
import BaeKitViews
import SwiftUI

/// A column of fields, each with its label beside it. A label is aligned to
/// the edge of its field (the trailing edge in a left-to-right language), as
/// macOS lays out a column of labelled fields: every label ends the same
/// distance from its box, however long the longest label is. With
/// `labelWidth`, the labels' column is that wide, as a board that sets it
/// draws it.
public struct FieldColumn<Rows: View>: View {
    @CountsBody(FieldColumn.self)
    private var countsBody

    let labelWidth: CGFloat?
    let rowSpacing: CGFloat
    private let rows: Rows

    public init(
        labelWidth: CGFloat? = nil,
        rowSpacing: CGFloat = ThemeSpace.related,
        @ViewBuilder rows: () -> Rows
    ) {
        self.labelWidth = labelWidth
        self.rowSpacing = rowSpacing
        self.rows = rows()
    }

    public var body: some View {
        Grid(
            alignment: .leading,
            horizontalSpacing: ThemeSpace.group,
            verticalSpacing: rowSpacing
        ) {
            rows
        }
        .environment(\.fieldLabelWidth, labelWidth)
        .countsLayout(countsBody)
    }
}

extension EnvironmentValues {
    /// The width of the label column of the `FieldColumn` around a view.
    @Entry
    var fieldLabelWidth: CGFloat?
}
