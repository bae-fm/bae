import BaeKit
import SwiftUI

/// A screen's navigation bar, 44 points tall: the back button in the accent,
/// named by where it goes (`back`, such as Settings; `backLabel` names it to
/// VoiceOver where the words leave it out), the `title` centred, or under the
/// bar at the large title's size (`large`) on a screen at the top of its
/// stack, and the screen's own actions at the end (`trailing`). The back
/// button closes the screen, or runs the environment's `iosBack` on a screen
/// no navigation stack pushed. `IosScreen` draws it when the screen has a
/// title or a back button.
///
/// bae draws its own because the system's bar draws the back button as a
/// glyph alone on glass, where the design system's names where it goes.
struct IosNavBar<Trailing: View>: View {
    private let title: Text?
    private let isLarge: Bool
    private let back: Text?
    private let backLabel: Text?
    private let trailing: Trailing

    @Environment(\.dismiss)
    private var dismiss
    @Environment(\.iosBack)
    private var iosBack

    /// The bar's height, as UIKit's navigation bar draws it.
    private static var height: CGFloat { 44 }
    /// The share of the bar's width an inline title may take.
    private static var titleShare: CGFloat { 0.6 }

    init(
        _ title: Text?,
        large: Bool = false,
        back: Text? = nil,
        backLabel: Text? = nil,
        @ViewBuilder trailing: () -> Trailing
    ) {
        self.title = title
        self.isLarge = large
        self.back = back
        self.backLabel = backLabel
        self.trailing = trailing()
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            bar
            if isLarge, let title {
                title
                    .themeText(.display)
                    .foregroundStyle(Theme.textPrimary)
                    .multilineTextAlignment(.leading)
                    .accessibilityAddTraits(.isHeader)
                    .padding(.horizontal, ThemeSpace.edge)
                    .padding(.bottom, ThemeSpace.related)
            }
        }
    }

    private var bar: some View {
        HStack(spacing: 0) {
            if let back {
                Button {
                    if let iosBack {
                        iosBack()
                    }
                    else {
                        dismiss()
                    }
                } label: {
                    HStack(spacing: ThemeSpace.inline) {
                        Image(systemName: "chevron.backward")
                            .themeIcon(.large)
                        back.themeText(.body)
                    }
                    .foregroundStyle(Theme.accent)
                    // The button is the chevron's and the words' whole box,
                    // to a finger and to VoiceOver, as the board's is.
                    .contentShape([.interaction, .accessibility], .rect)
                }
                .buttonStyle(.plain)
                .accessibilityLabel(backLabel ?? back)
                .accessibilitySortPriority(2)
            }
            Spacer(minLength: 0)
            HStack(spacing: ThemeSpace.group) { trailing }
                .foregroundStyle(Theme.accent)
        }
        .padding(.horizontal, ThemeSpace.related)
        .frame(height: Self.height)
        .overlay {
            if !isLarge, let title {
                title
                    .themeText(.heading)
                    .foregroundStyle(Theme.textPrimary)
                    .lineLimit(1)
                    .accessibilityAddTraits(.isHeader)
                    .accessibilitySortPriority(1)
                    .containerRelativeFrame(.horizontal) { width, _ in
                        width * Self.titleShare
                    }
            }
        }
        // VoiceOver reads the bar leading to trailing, as the boards do: the
        // actions' 44-point frames start above the back button's and the
        // title's boxes, so their tops alone would put the actions first.
        .accessibilityElement(children: .contain)
    }
}

extension IosNavBar where Trailing == EmptyView {
    init(
        _ title: Text?,
        large: Bool = false,
        back: Text? = nil,
        backLabel: Text? = nil
    ) {
        self.init(title, large: large, back: back, backLabel: backLabel) {
            EmptyView()
        }
    }
}
