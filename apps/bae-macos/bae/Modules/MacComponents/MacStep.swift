import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

/// One step of creating, joining or adding a device, centred in the welcome
/// window: a headline, an optional line under it in secondary text, then the
/// step's own content (a field, a code) and its buttons in `MacStepActions`,
/// a section apart. The welcome window has no title bar text, so the headline
/// is the only place that says where you are.
public struct MacStep<Content: View>: View {
    @CountsBody(MacStep.self)
    private var countsBody

    let title: String
    let text: String?
    private let content: Content

    public init(
        _ title: String,
        text: String? = nil,
        @ViewBuilder content: () -> Content
    ) {
        self.title = title
        self.text = text
        self.content = content()
    }

    /// The widest the headline and its line grow.
    private static var headWidth: CGFloat { 440 }

    public var body: some View {
        VStack(spacing: ThemeSpace.section) {
            VStack(spacing: ThemeSpace.compact) {
                BalancedText(
                    text: title,
                    role: .title,
                    color: NSColor(Theme.textPrimary),
                    maxWidth: Self.headWidth,
                    balances: true
                )
                if let text {
                    BalancedText(
                        text: text,
                        role: .body,
                        color: NSColor(Theme.textSecondary),
                        maxWidth: Self.headWidth,
                        balances: false
                    )
                }
            }
            content
        }
        .padding(.top, 56)
        .padding([.horizontal, .bottom], ThemeSpace.page)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .countsLayout(countsBody)
    }
}

/// Centred wrapping text in an AppKit text view, since SwiftUI's `Text` has
/// neither a line break strategy nor line balancing to set. A balanced text
/// takes the narrowest width that keeps its number of lines, so the lines
/// come out near equal. Other text keeps its last line from holding one word
/// alone.
private struct BalancedText: NSViewRepresentable {
    let text: String
    let role: ThemeText
    let color: NSColor
    let maxWidth: CGFloat
    let balances: Bool

    func makeNSView(context: Context) -> NSTextField {
        let field = NSTextField(wrappingLabelWithString: "")
        field.isSelectable = false
        field.setContentCompressionResistancePriority(
            .defaultLow,
            for: .horizontal
        )
        return field
    }

    func updateNSView(_ field: NSTextField, context: Context) {
        let style = NSMutableParagraphStyle()
        style.alignment = .center
        style.lineBreakStrategy = .pushOut
        field.attributedStringValue = NSAttributedString(
            string: text,
            attributes: [
                .font: role.nsFont,
                .kern: role.macOSTracking,
                .foregroundColor: color,
                .paragraphStyle: style,
            ]
        )
    }

    func sizeThatFits(
        _ proposal: ProposedViewSize,
        nsView field: NSTextField,
        context: Context
    ) -> CGSize? {
        var width = min(proposal.width ?? maxWidth, maxWidth)
        guard let cell = field.cell else {
            preconditionFailure("a text field made with a label has a cell")
        }
        func size(at width: CGFloat) -> NSSize {
            field.preferredMaxLayoutWidth = width
            return cell.cellSize(
                forBounds: NSRect(
                    x: 0,
                    y: 0,
                    width: width,
                    height: .greatestFiniteMagnitude
                )
            )
        }
        if balances {
            let height = size(at: width).height
            var narrow: CGFloat = 0
            while width - narrow > 0.5 {
                let middle = (narrow + width) / 2
                if size(at: middle).height > height {
                    narrow = middle
                }
                else {
                    width = middle
                }
            }
        }
        let fitted = size(at: width)
        // The view is as wide as its widest line, so the parent centres the
        // text and its box matches the text it holds, as the board's does.
        return CGSize(
            width: min(ceil(fitted.width), width),
            height: ceil(fitted.height)
        )
    }
}

/// A step's buttons, side by side and centred under what they act on, the
/// default on the right: list it last.
public struct MacStepActions<Content: View>: View {
    @CountsBody(MacStepActions.self)
    private var countsBody

    private let content: Content

    public init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.related) {
            content
        }
        .countsLayout(countsBody)
    }
}
