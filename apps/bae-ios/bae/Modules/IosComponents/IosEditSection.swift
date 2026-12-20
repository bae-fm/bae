import BaeKit
import BaeKitViews
import SwiftUI

/// What opens a section of the person editor: a label (Pictures, Other
/// names, Linked to) in tertiary text, set close over the section's content,
/// or the language control that switches the fields under it, which sits at
/// the body's spacing from its neighbours.
public struct IosEditSection<Content: View>: View {
    @CountsBody(IosEditSection.self)
    private var countsBody

    private let content: Content
    private let label: Bool

    /// The label `title`.
    public init(_ title: Text) where Content == Text {
        self.content = title
        self.label = true
    }

    /// The language control, or another `content` that switches fields.
    public init(@ViewBuilder language content: () -> Content) {
        self.content = content()
        self.label = false
    }

    public var body: some View {
        Group {
            if label {
                content
                    .themeText(.detail)
                    .foregroundStyle(Theme.textTertiary)
                    .multilineTextAlignment(.leading)
                    .accessibilityAddTraits(.isHeader)
                    .padding(.top, ThemeSpace.compact)
                    .padding(.bottom, -ThemeSpace.group)
            }
            else {
                content.padding(.top, ThemeSpace.compact)
            }
        }
        // The section spans the body's width, its label or control at the
        // leading edge.
        .frame(maxWidth: .infinity, alignment: .leading)
        .countsLayout(countsBody)
    }
}
