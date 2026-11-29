import BaeKit
import SwiftUI

/// An inset list of `IosRow`s and `IosTextField`s on the grouped background,
/// its corners rounded, with a hairline above every row but the first from
/// the row's text.
///
/// bae draws its own because the system's inset grouped list rounds its
/// corners wider than the design system's card, and is a scroll view of its
/// own where a screen's lists share one.
struct IosList<Content: View>: View {
    private let content: Content

    init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    var body: some View {
        Group(subviews: content) { rows in
            VStack(alignment: .leading, spacing: 0) {
                ForEach(rows) { row in
                    row.overlay(alignment: .top) {
                        Rectangle()
                            .fill(Theme.hairline)
                            .frame(height: ThemeSpace.hairline)
                            .padding(
                                .leading,
                                row.containerValues.iosListTextStart
                            )
                            .opacity(row.id == rows.first?.id ? 0 : 1)
                            .accessibilityHidden(true)
                    }
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(Theme.surface)
        .clipShape(.rect(cornerRadius: ThemeRadius.card))
    }
}

extension ContainerValues {
    /// How far in from the list's edge a row's text starts, where the
    /// hairline above the row starts.
    @Entry
    var iosListTextStart: CGFloat = ThemeSpace.edge
}
