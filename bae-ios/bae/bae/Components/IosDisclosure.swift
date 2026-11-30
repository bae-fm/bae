import BaeKit
import SwiftUI

/// A disclosure group in its own list, as SwiftUI's `DisclosureGroup` draws
/// one in an inset grouped list: the row with its `label` and the chevron in
/// the accent at its end, pointing forward while closed and down while open.
/// The rows it shows (the children) follow in the same list.
struct IosDisclosure<Children: View>: View {
    private let label: Text
    @Binding
    private var isOpen: Bool
    private let children: Children

    init(
        _ label: Text,
        isOpen: Binding<Bool>,
        @ViewBuilder children: () -> Children
    ) {
        self.label = label
        self._isOpen = isOpen
        self.children = children()
    }

    var body: some View {
        let target = !isOpen
        IosList {
            Button {
                isOpen = target
            } label: {
                HStack(spacing: ThemeSpace.group) {
                    label
                        .themeText(.body)
                        .foregroundStyle(Theme.textPrimary)
                        .multilineTextAlignment(.leading)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    Image(systemName: isOpen ? "chevron.down" : "chevron.forward")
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
            if isOpen {
                children
            }
        }
    }
}
