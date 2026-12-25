import BaeKit
import BaeKitViews
import SwiftUI

/// The measures of a settings box's rows and of the space between sections.
public enum RowMetrics {
    /// The least height of a row, the design system's `size-row`.
    static let height: CGFloat = 40
    /// A row's side inset.
    static let inset = ThemeSpace.group
    /// The space over and under a row's content.
    static let padding = ThemeSpace.related + ThemeSpace.line
    /// The space between a section and the one above.
    public static let sectionGap: CGFloat = 14
    /// Where a box puts a row of text that is not nested.
    static let placement = placement(
        top: padding,
        bottom: padding,
        minHeight: height
    )

    /// A row's placement with its own space over and under its content and
    /// its own least height.
    static func placement(
        top: CGFloat,
        bottom: CGFloat,
        minHeight: CGFloat
    ) -> MacRowPlacement {
        MacRowPlacement(
            insets: EdgeInsets(
                top: top,
                leading: inset,
                bottom: bottom,
                trailing: inset
            ),
            minHeight: minHeight
        )
    }
}

extension ContainerValues {
    /// The space over and under a row's content; a row holding a field is
    /// as tall as its field, so it takes less than a row of text.
    @Entry
    var rowVerticalInset: CGFloat = RowMetrics.padding

    /// The least height of the row: the design system's `size-row`, or none
    /// for a row that is a notice with a height of its own.
    @Entry
    var rowMinHeight: CGFloat = RowMetrics.height

    /// How far a row's text starts past the box's inset, set by
    /// `settingsRowIndent`.
    @Entry
    var rowIndent: CGFloat = 0

    /// Whether a section's footer is a block as wide as the box, with the
    /// section's gap above it, and not a note inset to the row labels: a
    /// row of buttons such as Invite… (set by `MacSheetFooter`) or a notice
    /// such as the line after a key call (set by `noticeFooter`).
    @Entry
    public var isBlockFooter = false

    /// Whether the view sits over its section's box, as the boards draw a
    /// notice about the section: set by `aboveBox`.
    @Entry
    public var isAboveBox = false
}

extension View {
    /// Places a filled notice in a settings box as the boards do: no space
    /// above it, 12 below, and the line above it kept; the notice has its own
    /// padding.
    public func settingsNoticeRow() -> some View {
        settingsRowInset(0).padding(.bottom, ThemeSpace.group)
    }

    /// Sets the space over and under this row's content, for a row that holds
    /// a field.
    public func settingsRowInset(_ inset: CGFloat) -> some View {
        containerValue(\.rowVerticalInset, inset)
    }

    /// Starts these rows `indent` past the box's inset, and the line between
    /// two of them with their text.
    func settingsRowIndent(_ indent: CGFloat) -> some View {
        padding(.leading, indent).containerValue(\.rowIndent, indent)
    }

    /// Lets this row be as short as its content: a notice has its own padding
    /// and is not taller than its words, as the board's is.
    public func settingsRowAsTallAsContent() -> some View {
        containerValue(\.rowMinHeight, 0)
    }
}

extension View {
    /// Draws this view as its section's footer notice: as wide as the box,
    /// not inset like a note.
    public func noticeFooter() -> some View {
        containerValue(\.isBlockFooter, true)
    }
}

extension View {
    /// Draws this view over its section's box, not as a row in it, with no
    /// space between: a notice about what the box holds.
    public func aboveBox() -> some View {
        containerValue(\.isAboveBox, true)
    }
}

extension View {
    /// Draws the rows of a settings box as the boards do: a label with its
    /// value or control at the right, and a row that is a button placed
    /// inside its button. A form takes its rows' form look from its style,
    /// so the style sets it; a box outside a form sets it itself. A row reads
    /// its placement from where its box declares its rows, not from where
    /// the box puts it, so this goes round that declaration.
    public func settingsRowControls() -> some View {
        labeledContentStyle(SettingsLabeledContentStyle())
            .environment(\.macRowPlacement, RowMetrics.placement)
    }
}

/// Rows on the surface with a line between each and the next, as a settings
/// form draws a section's, for a box that is not part of a form: a popover's.
public struct MacBox<Content: View>: View {
    @CountsBody(MacBox.self)
    private var countsBody

    private let empty: LocalizedStringResource?
    private let content: Content

    public init(
        empty: LocalizedStringResource? = nil,
        @ViewBuilder content: () -> Content
    ) {
        self.empty = empty
        self.content = content()
    }

    public var body: some View {
        Group(subviews: content) { rows in
            if let empty, rows.isEmpty {
                Text(empty)
                    .foregroundStyle(Theme.textSecondary)
                    .frame(maxWidth: .infinity, minHeight: 108)
                    .card()
            }
            else {
                MacBoxRows(rows: Array(rows))
            }
        }
        .settingsRowControls()
        .countsLayout(countsBody)
    }
}

/// A box's title: secondary text, so it reads apart from the rows under it.
extension View {
    public func settingsSectionTitle() -> some View {
        themeText(.strong)
            .foregroundStyle(Theme.textSecondary)
            .padding(.horizontal, ThemeSpace.inline)
            .padding(.bottom, ThemeSpace.compact)
    }
}

/// A `MacBox` under its title, for a section that is not part of a form:
/// a popover's.
public struct SettingsTitledBox<Content: View>: View {
    @CountsBody(SettingsTitledBox.self)
    private var countsBody

    let title: Text?
    @ViewBuilder
    let content: Content

    public init(
        title: Text?,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.content = content()
    }

    /// The space between a section and the one above.
    public static var sectionGap: CGFloat { RowMetrics.sectionGap }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            if let title {
                title.settingsSectionTitle()
            }
            MacBox { content }
        }
        .countsLayout(countsBody)
    }
}

/// Rows on the surface, a faint line between each and the next unless the
/// next belongs to it. The line starts where the text of the less indented of
/// the two rows does.
public struct MacBoxRows: View {
    @CountsBody(MacBoxRows.self)
    private var countsBody

    let rows: [Subview]

    public init(
        rows: [Subview]
    ) {
        self.rows = rows
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            ForEach(Array(rows.enumerated()), id: \.offset) { index, row in
                let join = row.containerValues.rowJoin
                let joins = join != .none
                if index > 0, !joins {
                    MacDivider(faint: true)
                        .padding(
                            .leading,
                            min(
                                rows[index - 1].containerValues.rowIndent,
                                row.containerValues.rowIndent
                            )
                        )
                        .padding(.horizontal, RowMetrics.inset)
                }
                // A row that is a button places itself, in the placement
                // `settingsRowControls` gives it: such a row holds text, and
                // nests under no other.
                if row.containerValues.placesItselfInRow {
                    row
                }
                else {
                    let inset = row.containerValues.rowVerticalInset
                    // A nested row keeps its own space below it, as the
                    // boards' do. The blocks that belong to the one above
                    // are 8 apart and the last has 12 below.
                    let nextJoins =
                        index + 1 < rows.count
                        && rows[index + 1].containerValues.rowJoin != .none
                    let bottom =
                        join == .block
                        ? (nextJoins ? ThemeSpace.related : ThemeSpace.group)
                        : inset
                    let placement = RowMetrics.placement(
                        top: inset,
                        bottom: bottom,
                        minHeight: row.containerValues.rowMinHeight
                    )
                    row.placedInRow(
                        joins ? placement.joiningRowAbove() : placement
                    )
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .card()
        .countsLayout(countsBody)
    }
}

/// A label at the left and its value or control at the right, in the rows of
/// a settings box. The label takes the room the value and control leave, as
/// the board's does, so a label that is a button spans it.
private struct SettingsLabeledContentStyle: LabeledContentStyle {
    func makeBody(configuration: Configuration) -> some View {
        HStack(spacing: RowMetrics.inset) {
            configuration.label
                .frame(maxWidth: .infinity, alignment: .leading)
            configuration.content
        }
    }
}
