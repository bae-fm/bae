import BaeKit
import BaeKitViews
import SwiftUI

/// A section of a grouped form that folds part of one group away: its own
/// box, the chevron centred in the leading column so it has room to turn,
/// pointing forward and turning down when open. The label and the rows it shows
/// start on that column's edge, as `MacItem`'s text does. It starts closed,
/// and the person's clicks on its label open and close it.
public struct MacDisclosure<Label: View, Content: View>: View {
    @CountsBody(MacDisclosure.self)
    private var countsBody

    @State
    private var isExpanded = false
    @ViewBuilder
    let content: Content
    @ViewBuilder
    let label: Label

    public init(
        @ViewBuilder content: () -> Content,
        @ViewBuilder label: () -> Label
    ) {
        self.content = content()
        self.label = label()
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        Section {
            Button {
                isExpanded.toggle()
            } label: {
                MacItem {
                    DisclosureChevron(isExpanded: isExpanded)
                        .themeIcon(.small)
                        .foregroundStyle(Theme.textSecondary)
                } content: {
                    label
                }
                .placedInRow(RowMetrics.placement)
                .contentShape(Rectangle())
            }
            .buttonStyle(.accentPlain)
            .accessibilityAddTraits(.isHeader)
            .containerValue(\.placesItselfInRow, true)
            if isExpanded {
                Group { content }
                    .padding(.leading, ThemeSize.lead + ThemeSpace.related)
            }
        }
    }
}
