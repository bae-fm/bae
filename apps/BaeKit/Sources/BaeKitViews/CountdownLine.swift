import BaeKit
import SwiftUI

#if canImport(AppKit)
    import AppKit

    private typealias LabelFont = NSFont
#else
    import UIKit

    private typealias LabelFont = UIFont
#endif

/// A countdown's line in a label that ticks, so that a new second draws the
/// label again and lays out nothing. The line is in the text role `text` and
/// the color `color`, aligned as `alignment` says. The label's box fits the
/// widest line the countdown has left to show: on macOS on one line, and on iOS
/// wrapped at the width offered.
public struct CountdownLine: View {
    @CountsBody(CountdownLine.self)
    private var countsBody

    private let countdown: BridgeCountdown
    private let text: ThemeText
    private let color: Color
    private let alignment: TextAlignment

    public init(
        _ countdown: BridgeCountdown,
        text: ThemeText,
        color: Color,
        alignment: TextAlignment
    ) {
        self.countdown = countdown
        self.text = text
        self.color = color
        self.alignment = alignment
    }

    public var body: some View {
        CountdownTimeline(countdown) { line in
            CountdownLineLabel(
                countdown: countdown,
                line: line,
                text: text,
                color: color,
                alignment: alignment
            )
            // The label's box is its countdown's.
            .id(countdown)
            // SwiftUI gives a UIKit label no trait from this modifier, so
            // the iOS label sets its own.
            #if canImport(AppKit)
                .accessibilityAddTraits(.updatesFrequently)
            #endif
        }
        .countsLayout(countsBody)
    }
}

extension BridgeCountdown {
    /// The widest of the lines the countdown has left to show at `now`, down
    /// to zero seconds, as `font` draws each.
    fileprivate func widestLine(at now: Date, in font: LabelFont) -> String {
        func width(_ line: String) -> CGFloat {
            (line as NSString).size(withAttributes: [.font: font]).width
        }
        return secondsToMeasure(at: now)
            .map(line(secondsLeft:))
            .reduce("") { width($1) > width($0) ? $1 : $0 }
    }

    /// The seconds whose lines, in digits of one width, are as wide as each
    /// line the countdown has left to show at `now`: the first hundred numbers
    /// of each count of digits. A whole number's plural form depends on its
    /// last two digits, apart from the smallest numbers and round millions, so
    /// those hundred take each form of their count of digits. A provider's wait
    /// has no longest length, and this way a long one measures few lines.
    func secondsToMeasure(at now: Date) -> [Int] {
        let left = secondsLeft(at: now)
        var measured: [Int] = []
        var first = 0
        var following = 10
        while first <= left {
            measured += first...min(left, following - 1, first + 99)
            first = following
            following *= 10
        }
        return measured
    }
}

extension EnvironmentValues {
    /// `alignment` as an AppKit or UIKit label takes it.
    fileprivate func labelAlignment(
        _ alignment: TextAlignment
    ) -> NSTextAlignment {
        switch alignment {
        case .leading: .natural
        case .center: .center
        case .trailing: layoutDirection == .rightToLeft ? .left : .right
        }
    }
}

#if canImport(AppKit)
    /// The line on one line of a label as wide as the widest one.
    private struct CountdownLineLabel: NSViewRepresentable {
        let countdown: BridgeCountdown
        let line: String
        let text: ThemeText
        let color: Color
        let alignment: TextAlignment

        func makeNSView(context: Context) -> TickingLabel {
            let font = text.tabularNSFont
            let widest = countdown.widestLine(
                at: CurrentMoment.resolve(context.environment.clockNow),
                in: font
            )
            let label = TickingLabel(
                font: font,
                color: NSColor(color),
                alignment: context.environment.labelAlignment(alignment),
                width: .widest(widest),
                height: .line
            )
            label.show(line)
            return label
        }

        func updateNSView(_ label: TickingLabel, context _: Context) {
            label.show(line)
        }

        func sizeThatFits(
            _: ProposedViewSize,
            nsView label: TickingLabel,
            context _: Context
        ) -> CGSize? {
            label.intrinsicContentSize
        }
    }
#else
    /// The line in a label whose box is the widest line's, wrapped at the
    /// width offered.
    private struct CountdownLineLabel: UIViewRepresentable {
        let countdown: BridgeCountdown
        let line: String
        let text: ThemeText
        let color: Color
        let alignment: TextAlignment

        func makeUIView(context: Context) -> CountdownUILabel {
            CountdownUILabel(
                widest: countdown.widestLine(
                    at: CurrentMoment.resolve(context.environment.clockNow),
                    in: text.tabularUIFont(
                        at: context.environment.dynamicTypeSize
                    )
                )
            )
        }

        func updateUIView(_ label: CountdownUILabel, context: Context) {
            label.show(
                line,
                role: text,
                textSize: context.environment.dynamicTypeSize,
                color: UIColor(color),
                alignment: context.environment.labelAlignment(alignment)
            )
        }

        func sizeThatFits(
            _ proposal: ProposedViewSize,
            uiView label: CountdownUILabel,
            context _: Context
        ) -> CGSize? {
            label.box(offered: proposal.width)
        }
    }

    extension ThemeText {
        /// `uiFont` with its digits each as wide as the others.
        fileprivate func tabularUIFont(at size: DynamicTypeSize) -> UIFont {
            uiFont(at: size).monospacedDigits
        }
    }

    /// A ticking label that wraps, with each line the role's line height.
    private final class CountdownUILabel: TickingUILabel {
        private let widest: String
        private var attributes: [NSAttributedString.Key: Any] = [:]
        private var lineHeight: CGFloat = 0
        private var lineSpacing: CGFloat = 0

        init(widest: String) {
            self.widest = widest
            super.init()
            numberOfLines = 0
            accessibilityTraits = [.staticText, .updatesFrequently]
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) {
            fatalError()
        }

        /// Show `line`, writing the label only when it shows something else.
        func show(
            _ line: String,
            role: ThemeText,
            textSize: DynamicTypeSize,
            color: UIColor,
            alignment: NSTextAlignment
        ) {
            let font = role.tabularUIFont(at: textSize)
            if self.font != font {
                self.font = font
            }
            lineHeight = role.uiLineHeight(at: textSize)
            lineSpacing = role.uiLineSpacing(at: textSize)
            let paragraph = NSMutableParagraphStyle()
            paragraph.alignment = alignment
            paragraph.lineSpacing = lineSpacing
            attributes = [
                .font: font, .foregroundColor: color,
                .paragraphStyle: paragraph,
            ]
            let shown = NSAttributedString(string: line, attributes: attributes)
            if attributedText != shown {
                attributedText = shown
            }
        }

        /// The widest line's box at the width `offered`: as wide as the line,
        /// or once it wraps, as the width offered, and a role's line height for
        /// each of its lines, or the words' own height where the font's lines
        /// are taller, as they are at the largest text sizes.
        func box(offered: CGFloat?) -> CGSize {
            let limit = min(
                offered ?? .greatestFiniteMagnitude,
                .greatestFiniteMagnitude
            )
            let words = NSAttributedString(
                string: widest,
                attributes: attributes
            )
            .boundingRect(
                with: CGSize(width: limit, height: .greatestFiniteMagnitude),
                options: .usesLineFragmentOrigin,
                context: nil
            )
            // The words' height has the line spacing between lines only.
            let lines =
                ((words.height + lineSpacing) / (font.lineHeight + lineSpacing))
                .rounded()
            return CGSize(
                width: lines > 1 ? limit : words.width.rounded(.up),
                height: max(lines * lineHeight, words.height.rounded(.up))
            )
        }
    }
#endif
