import BaeKit
import BaeKitViews
import SwiftUI

/// A step of a flow that fills the screen, such as joining a library: its
/// `title` and the `text` under it, centred over its content; `top` sets
/// them at the top, aligned to the start, as a step does while the keyboard
/// is up.
public struct IosStep<Content: View>: View {
    @CountsBody(IosStep.self)
    private var countsBody

    private let title: String
    private let text: String?
    private let isTop: Bool
    private let content: Content

    public init(
        _ title: String,
        text: String? = nil,
        top: Bool = false,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.text = text
        self.isTop = top
        self.content = content()
    }

    public var body: some View {
        VStack(spacing: ThemeSpace.section) {
            if !isTop {
                Spacer(minLength: 0)
            }
            VStack(
                alignment: isTop ? .leading : .center,
                spacing: ThemeSpace.related
            ) {
                BalancedLines {
                    Text(verbatim: title)
                        .themeText(.title)
                        .foregroundStyle(Theme.textPrimary)
                        .accessibilityAddTraits(.isHeader)
                }
                if let text {
                    BalancedLines {
                        Text(verbatim: text)
                            .themeText(.body)
                            .foregroundStyle(Theme.textSecondary)
                    }
                }
            }
            .multilineTextAlignment(isTop ? .leading : .center)
            .frame(maxWidth: .infinity, alignment: isTop ? .leading : .center)
            .padding(.horizontal, ThemeSpace.edge)
            content
            Spacer(minLength: 0)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .padding(.top, ThemeSpace.section)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.page)
        .countsLayout(countsBody)
    }
}
