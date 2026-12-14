import BaeKit
import BaeKitViews
import SwiftUI

/// A disclosure group in its own list, as SwiftUI's `DisclosureGroup` draws
/// one in an inset grouped list: the row with its `label` and the chevron in
/// the accent at its end, pointing forward while closed and down while open.
/// The rows it shows (the children) follow in the same list. The caller keeps
/// whether it is open, as `DisclosureGroup`'s `isExpanded`.
public struct IosDisclosure<Children: View>: View {
    @CountsBody(IosDisclosure.self)
    private var countsBody

    private let label: Text
    @Binding
    private var isExpanded: Bool
    private let children: Children

    public init(
        _ label: Text,
        isExpanded: Binding<Bool>,
        @ViewBuilder children: () -> Children
    ) {
        self.label = label
        _isExpanded = isExpanded
        self.children = children()
    }

    public var body: some View {
        let target = !isExpanded
        IosList {
            Button {
                isExpanded = target
            } label: {
                HStack(spacing: ThemeSpace.group) {
                    label
                        .themeText(.body)
                        .foregroundStyle(Theme.textPrimary)
                        .multilineTextAlignment(.leading)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    Image(systemName: isExpanded ? "chevron.down" : "chevron.forward")
                        .themeIcon(.small)
                        .foregroundStyle(Theme.accent)
                        .accessibilityHidden(true)
                }
                .padding(.vertical, ThemeSpace.fieldInset)
                .padding(.horizontal, ThemeSpace.edge)
                .frame(minHeight: ThemeSize.hitTarget)
                .contentShape([.interaction, .accessibility], .rect)
            }
            .buttonStyle(IosRowPressStyle())
            if isExpanded {
                children
            }
        }
        .countsLayout(countsBody)
    }
}
