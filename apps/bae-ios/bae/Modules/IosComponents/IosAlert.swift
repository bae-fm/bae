import BaeKit
import BaeKitViews
import SwiftUI

/// One button of an `IosAlert`: `preferred` draws the one the person most
/// likely wants in the accent and the bold weight, `destructive` draws it in
/// red, and every other button draws in the text colour.
public struct IosAlertButton {
    let label: String
    let isPreferred: Bool
    let isDestructive: Bool
    let action: () -> Void

    public init(
        _ label: String,
        preferred: Bool = false,
        destructive: Bool = false,
        action: @escaping () -> Void = {}
    ) {
        self.label = label
        self.isPreferred = preferred
        self.isDestructive = destructive
        self.action = action
    }
}

/// What asks the person to decide, centred over a dimmed screen: its
/// `title`, the `message` under it, any content under the message (such as a
/// quiet notice), and its `buttons`. Two are side by side when the words of
/// each fit on one line there, and stacked otherwise, the second on top, so
/// the one that dismisses or declines is passed first. More are stacked in
/// their order. Each button runs its action, then closes the alert
/// (`isPresented`). Placed in an `IosScreen`'s overlay while it shows,
/// it covers the whole screen, the bars included, and centres on it. In one
/// too tall for the screen, the title, the message and the content scroll
/// together, and the buttons stay under them.
///
/// The alert is 270 points wide, as the boards draw it, and at the
/// accessibility text sizes 320, as iOS's own alert is. It draws its text at
/// the largest size, up to the person's, at which each word of its title,
/// message and buttons fits on a line (`IosAlertWords`).
///
/// bae draws its own because the system's alert draws its buttons as
/// capsules, where the design system's are separated by hairlines.
public struct IosAlert<Content: View>: View {
    @CountsBody(IosAlert.self)
    private var countsBody

    private let title: String
    private let message: String?
    @Binding
    private var isPresented: Bool
    private let buttons: [IosAlertButton]
    private let content: Content

    @Environment(\.dynamicTypeSize)
    private var dynamicTypeSize

    public init(
        _ title: String,
        message: String? = nil,
        isPresented: Binding<Bool>,
        buttons: [IosAlertButton],
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.message = message
        self._isPresented = isPresented
        self.buttons = buttons
        self.content = content()
    }

    public var body: some View {
        // `safe` is the space inside the safe area, and `whole` the space the
        // alert centres in: the whole screen, the bars included, and above
        // the keyboard while it is up.
        GeometryReader { safe in
            GeometryReader { whole in
                // The part of `whole` below the safe area: the home
                // indicator's, and none while the keyboard covers it.
                let top = safe.safeAreaInsets.top
                let foot = whole.size.height - top - safe.size.height
                ZStack {
                    Theme.scrim
                        .ignoresSafeArea()
                        .accessibilityHidden(true)
                    // The alert stays in the centre, so the larger of the two
                    // insets is its margin at both ends.
                    panel.padding(.vertical, max(top, foot, ThemeSpace.edge))
                }
            }
            .ignoresSafeArea(.container)
        }
        .countsLayout(countsBody)
    }

    private var panel: some View {
        let textSize = textSize
        return VStack(spacing: 0) {
            // The words take the height that the buttons leave, and scroll
            // when they are taller. They are drawn once: `ViewThatFits`
            // would build a second copy to measure again at each change in
            // them, such as a countdown's second.
            ContentHeightLayout {
                // A scroll view that meets the safe area's edge draws on
                // past it, above the alert, unless clipped.
                ScrollView { words(at: textSize) }
                    .scrollBounceBehavior(.basedOnSize)
                    .clipped()
            }
            Rectangle()
                .fill(Theme.hairline)
                .frame(height: ThemeSpace.hairline)
            Group {
                if buttons.count == 2 {
                    ViewThatFits(in: .horizontal) {
                        ButtonPairRow { buttonList(buttons, divider: .vertical) }
                        // VoiceOver reads them from the top, as they show.
                        column(buttons.reversed())
                    }
                }
                else {
                    column(buttons)
                }
            }
            // The buttons keep their height, and the hairline between two
            // side by side takes the row's.
            .fixedSize(horizontal: false, vertical: true)
        }
        .dynamicTypeSize(textSize)
        .frame(width: width)
        .background(
            Theme.surfaceElevated,
            in: .rect(cornerRadius: ThemeRadius.panel)
        )
        .accessibilityElement(children: .contain)
        .accessibilityLabel(Text(verbatim: title))
        .accessibilityAddTraits(.isModal)
    }

    private var width: CGFloat {
        dynamicTypeSize.isAccessibilitySize ? 320 : 270
    }

    private var titleWords: IosAlertWords {
        IosAlertWords(
            words: RoleWords(text: title, role: .heading),
            lineWidth: width - 2 * ThemeSpace.edge
        )
    }

    private var messageWords: IosAlertWords? {
        message.map { message in
            IosAlertWords(
                words: RoleWords(text: message, role: .detail),
                lineWidth: width - 2 * ThemeSpace.edge
            )
        }
    }

    /// The size the alert draws its text at.
    private var textSize: DynamicTypeSize {
        var words = [titleWords]
        if let messageWords {
            words.append(messageWords)
        }
        words += buttons.map { button in
            IosAlertWords(
                words: RoleWords(text: button.label, role: role(of: button)),
                lineWidth: width - 2 * ThemeSpace.related
            )
        }
        return IosAlertWords.textSize(keepingWhole: words, upTo: dynamicTypeSize)
    }

    /// The title, the message and the content, drawn at the text size `size`.
    private func words(at size: DynamicTypeSize) -> some View {
        VStack(spacing: ThemeSpace.line) {
            balancedText(title, role: titleWords.words.role, at: size, isHeader: true)
            if let messageWords {
                balancedText(
                    messageWords.words.text,
                    role: messageWords.words.role,
                    at: size,
                    isHeader: false
                )
            }
            content
        }
        .foregroundStyle(Theme.textPrimary)
        .multilineTextAlignment(.center)
        .frame(maxWidth: .infinity)
        .padding(.top, ThemeSpace.section)
        .padding(.horizontal, ThemeSpace.edge)
        .padding(.bottom, ThemeSpace.edge)
    }

    /// One button of an alert has colour: the preferred one, or red for one
    /// that destroys.
    private func colour(of button: IosAlertButton) -> Color {
        if button.isDestructive { return Theme.danger }
        return button.isPreferred ? Theme.accent : Theme.textPrimary
    }

    private func role(of button: IosAlertButton) -> ThemeText {
        button.isPreferred ? .heading : .body
    }

    private func column(_ buttons: [IosAlertButton]) -> some View {
        VStack(spacing: 0) { buttonList(buttons, divider: .horizontal) }
    }

    /// `buttons` in their order, a hairline between each two along
    /// `divider`'s axis.
    private func buttonList(_ buttons: [IosAlertButton], divider: Axis) -> some View {
        ForEach(Array(buttons.enumerated()), id: \.offset) { index, button in
            if index > 0 {
                Rectangle()
                    .fill(Theme.hairline)
                    .frame(
                        width: divider == .vertical ? ThemeSpace.hairline : nil,
                        height: divider == .horizontal
                            ? ThemeSpace.hairline : nil
                    )
            }
            Button {
                button.action()
                isPresented = false
            } label: {
                Text(verbatim: button.label)
                    .themeText(role(of: button))
                    .foregroundStyle(colour(of: button))
                    .multilineTextAlignment(.center)
                    .padding(.horizontal, ThemeSpace.related)
                    .frame(maxWidth: .infinity, minHeight: ThemeSize.hitTarget)
                    .contentShape(.rect)
            }
            .buttonStyle(.plain)
        }
    }
}

extension IosAlert where Content == EmptyView {
    public init(
        _ title: String,
        message: String? = nil,
        isPresented: Binding<Bool>,
        buttons: [IosAlertButton]
    ) {
        self.init(
            title,
            message: message,
            isPresented: isPresented,
            buttons: buttons
        ) {
            EmptyView()
        }
    }
}

/// Its one subview, a scroll view, as tall as what it holds, or as the height
/// offered when that is less.
private struct ContentHeightLayout: GuidelessLayout {
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        let whole = subviews[0].sizeThatFits(ProposedViewSize(width: proposal.width, height: nil))
        return CGSize(
            width: whole.width,
            height: min(whole.height, proposal.height ?? whole.height)
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal _: ProposedViewSize,
        subviews: Subviews,
        cache _: inout ()
    ) {
        subviews[0].place(at: bounds.origin, proposal: ProposedViewSize(bounds.size))
    }
}

/// Two buttons side by side, each as wide as the other, with the hairline
/// between them. Its ideal width is the narrowest at which each button's words
/// stay on one line, which is the width `ViewThatFits` asks it for.
private struct ButtonPairRow: GuidelessLayout {
    func sizeThatFits(proposal: ProposedViewSize, subviews: Subviews, cache _: inout ()) -> CGSize {
        let width = buttonWidth(in: proposal.width, of: subviews)
        let proposed = ProposedViewSize(width: width, height: nil)
        return CGSize(
            width: 2 * width + ThemeSpace.hairline,
            height: max(
                subviews[0].sizeThatFits(proposed).height,
                subviews[2].sizeThatFits(proposed).height
            )
        )
    }

    func placeSubviews(
        in bounds: CGRect,
        proposal _: ProposedViewSize,
        subviews: Subviews,
        cache _: inout ()
    ) {
        let width = buttonWidth(in: bounds.width, of: subviews)
        var x = bounds.minX
        for (subview, width) in zip(subviews, [width, ThemeSpace.hairline, width]) {
            subview.place(
                at: CGPoint(x: x, y: bounds.minY),
                proposal: ProposedViewSize(width: width, height: bounds.height)
            )
            x += width
        }
    }

    /// Half of `offered` beside the hairline, or with no width offered, the
    /// wider button's own.
    private func buttonWidth(in offered: CGFloat?, of subviews: Subviews) -> CGFloat {
        guard let offered else {
            return max(
                subviews[0].sizeThatFits(.unspecified).width,
                subviews[2].sizeThatFits(.unspecified).width
            )
        }
        return max(0, offered - ThemeSpace.hairline) / 2
    }
}
