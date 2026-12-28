import BaeKit
import BaeKitViews
import SwiftUI

/// A line of progress: the phase, a bar filling the rest of the line, and an
/// optional count ("112 / 130"), in the surrounding font. The bar is a fill
/// the line is given, or one set straight from a fast stream.
public struct MacProgressLine<Label: View, Bar: View>: View {
    @CountsBody(MacProgressLine.self)
    private var countsBody

    let bar: Bar
    /// The count after the bar. Nil when the line has only a phase to name.
    let detail: String?
    /// The widest words the count can show, whose width it keeps, so that the
    /// bar keeps its own as the count changes. Nil when the line has no count
    /// that changes.
    let widestDetail: String?
    let label: Label
    /// The words VoiceOver reads for the bar: the phase, as text.
    let barName: String

    public init(
        bar: Bar,
        detail: String? = nil,
        widestDetail: String? = nil,
        barName: String,
        @ViewBuilder label: () -> Label
    ) {
        self.bar = bar
        self.detail = detail
        self.widestDetail = widestDetail
        self.barName = barName
        self.label = label()
    }

    public var body: some View {
        // The phase at its own width and the bar filling the rest, with the
        // count if all three fit; without the count if two fit; otherwise
        // the phase takes all the room but the bar's least width and
        // truncates. The truncated phase fills that room, so the bar is
        // not left the part of a character the cut leaves over.
        ViewThatFits(in: .horizontal) {
            line(detail: detail, phase: .whole)
            line(detail: nil, phase: .whole)
            line(detail: nil, phase: .cut)
        }
        .countsLayout(countsBody)
    }

    private enum Phase {
        case whole
        case cut
    }

    private func line(detail: String?, phase: Phase) -> some View {
        HStack(spacing: ThemeSpace.related) {
            switch phase {
            case .whole:
                label
                    .foregroundStyle(Theme.textSecondary)
                    .fixedSize(horizontal: true, vertical: false)
            case .cut:
                label
                    .foregroundStyle(Theme.textSecondary)
                    .cutLine(.prose)
                    .frame(maxWidth: .infinity, alignment: .leading)
                    .layoutPriority(1)
            }
            bar
                .frame(minWidth: 48)
                .accessibilityLabel(barName)
            if let detail {
                ZStack(alignment: .trailing) {
                    if let widestDetail {
                        Text(widestDetail).hidden()
                    }
                    Text(detail)
                }
                .monospacedDigit()
                .lineLimit(1)
                .foregroundStyle(Theme.textSecondary)
                .fixedSize()
            }
        }
    }
}

extension MacProgressLine where Bar == ProgressTrackBar {
    /// A line whose bar fills to `progress`: 0...1 for a determinate fill,
    /// nil for the indeterminate marching pill.
    public init(
        progress: Double?,
        detail: String? = nil,
        widestDetail: String? = nil,
        barName: String,
        @ViewBuilder label: () -> Label
    ) {
        self.init(
            bar: ProgressTrackBar(progress: progress),
            detail: detail,
            widestDetail: widestDetail,
            barName: barName,
            label: label
        )
    }
}

extension MacProgressLine where Label == Text, Bar == ProgressTrackBar {
    public init(
        _ label: String,
        progress: Double?,
        detail: String? = nil,
        widestDetail: String? = nil
    ) {
        self.init(
            progress: progress,
            detail: detail,
            widestDetail: widestDetail,
            barName: label
        ) {
            Text(label)
        }
    }
}

extension MacProgressLine where Label == Text {
    public init(_ label: String, bar: Bar) {
        self.init(bar: bar, barName: label) { Text(label) }
    }
}
