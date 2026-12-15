import BaeKit
import BaeKitViews
import SwiftUI

/// One part of `IosStorageUsage`'s key: its colour's dot, its `title` in
/// secondary text and its `size`.
struct IosUsageKey: View {
    @CountsBody(IosUsageKey.self)
    private var countsBody

    private let color: Color
    private let title: String
    private let size: String

    /// The dot's side, as the board draws it.
    private static var dot: CGFloat { 8 }

    init(color: Color, title: String, size: String) {
        self.color = color
        self.title = title
        self.size = size
    }

    var body: some View {
        HStack(spacing: ThemeSpace.inline) {
            Circle()
                .fill(color)
                .frame(width: Self.dot, height: Self.dot)
                .accessibilityHidden(true)
            Text(verbatim: title)
                .foregroundStyle(Theme.textSecondary)
            Text(verbatim: size)
                .foregroundStyle(Theme.textPrimary)
                .monospacedDigit()
        }
        .themeText(.detail)
        .lineLimit(1)
        .fixedSize()
        .accessibilityElement(children: .combine)
        .countsLayout(countsBody)
    }
}
