import BaeKit
import BaeKitViews
import SwiftUI

public enum StableOptionalTextForeground {
    case primary
    case secondary
}

public struct StableOptionalText: View {
    @CountsBody(StableOptionalText.self)
    private var countsBody

    let text: String?
    let role: ThemeText
    let foreground: StableOptionalTextForeground
    let lineLimit: Int?

    public init(
        text: String?,
        role: ThemeText,
        foreground: StableOptionalTextForeground = .primary,
        lineLimit: Int? = nil
    ) {
        self.text = text
        self.role = role
        self.foreground = foreground
        self.lineLimit = lineLimit
    }

    public var body: some View {
        ZStack(alignment: .leading) {
            // One line of the role's text, so the view keeps its height with
            // no text.
            Text(verbatim: " ")
                .themeText(role)
                .lineLimit(1)
                .hidden()
                .accessibilityHidden(true)
            styledText
                .opacity(hasText ? 1 : 0)
                .allowsHitTesting(hasText)
                .accessibilityHidden(!hasText)
        }
        .countsLayout(countsBody)
    }

    @ViewBuilder
    private var styledText: some View {
        switch foreground {
        case .primary:
            baseText
        case .secondary:
            baseText.foregroundStyle(Theme.textSecondary)
        }
    }

    private var baseText: some View {
        Text(displayText)
            .themeText(role)
            .lineLimit(lineLimit)
    }

    private var hasText: Bool {
        text != nil
    }

    private var displayText: String {
        switch text {
        case .some(let text):
            text
        case .none:
            " "
        }
    }
}
