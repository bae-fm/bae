import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

/// The pill of choices the design draws for a few exclusive options: a `tile`
/// track 28 high, the chosen option on a raised fill. `off` dims the whole
/// control while none of its options can be chosen.
public struct MacSegmentedControl: View {
    @CountsBody(MacSegmentedControl.self)
    private var countsBody

    public struct Segment {
        let label: String
        let systemImage: String?
        /// Whether the segment is the chosen one.
        var isSelected = false
        /// What choosing the segment does.
        var choose: () -> Void = {}

        public init(
            label: String,
            systemImage: String?,
            isSelected: Bool = false,
            choose: @escaping () -> Void = {}
        ) {
            self.label = label
            self.systemImage = systemImage
            self.isSelected = isSelected
            self.choose = choose
        }
    }

    let segments: [Segment]
    var off = false
    /// The track fills the width it is given, as the field beside a label
    /// does, with the options at its start.
    var fillsWidth = false

    /// Where each segment is, in the control's own space, for the radio
    /// buttons that assistive technology reads.
    @State
    private var frames: [Int: CGRect] = [:]

    /// A control whose chosen segment is the one at `selectedIndex`.
    public init(
        selectedIndex: Binding<Int>,
        segments: [Segment],
        off: Bool = false,
        fillsWidth: Bool = false
    ) {
        self.init(
            segments: segments.enumerated()
                .map { index, segment in
                    Segment(
                        label: segment.label,
                        systemImage: segment.systemImage,
                        isSelected: index == selectedIndex.wrappedValue,
                        choose: { selectedIndex.wrappedValue = index }
                    )
                },
            off: off,
            fillsWidth: fillsWidth
        )
    }

    /// A control whose segments each say whether they are chosen and what
    /// choosing them does.
    public init(
        segments: [Segment],
        off: Bool = false,
        fillsWidth: Bool = false
    ) {
        self.segments = segments
        self.off = off
        self.fillsWidth = fillsWidth
    }

    public var body: some View {
        HStack(spacing: 0) {
            ForEach(Array(segments.enumerated()), id: \.offset) {
                index,
                segment in
                let isSelected = segment.isSelected
                Button {
                    segment.choose()
                } label: {
                    HStack(spacing: ThemeSpace.inline) {
                        if let image = segment.systemImage {
                            Image(systemName: image)
                                .themeIcon(.small)
                        }
                        Text(verbatim: segment.label)
                            .themeText(.body)
                    }
                    .padding(.horizontal, 14)
                    .frame(maxHeight: .infinity)
                    .background {
                        if isSelected {
                            Capsule().fill(Theme.hover)
                            Capsule().fill(Theme.hairlineStrong)
                        }
                    }
                    .contentShape(Capsule())
                }
                .buttonStyle(.plain)
                .accentFocusRing(cornerRadius: .infinity)
                .onGeometryChange(for: CGRect.self) {
                    $0.frame(in: .named(Self.space))
                } action: {
                    frames[index] = $0
                }
            }
        }
        .coordinateSpace(.named(Self.space))
        // Assistive technology reads the control as the radio group it is,
        // one radio button for each choice, each where its segment is.
        .accessibilityHidden(true)
        .overlay {
            MacRadioGroupAccessibility(
                labels: segments.map(\.label),
                frames: segments.indices.map { frames[$0] },
                isSelected: segments.map(\.isSelected),
                isEnabled: !off,
                select: { segments[$0].choose() }
            )
        }
        .padding(3)
        .frame(
            maxWidth: fillsWidth ? .infinity : nil,
            alignment: .leading
        )
        .frame(height: ThemeSize.hitTarget)
        .background(Theme.tile, in: Capsule())
        .fixedSize(horizontal: !fillsWidth, vertical: true)
        .allowsHitTesting(!off)
        .opacity(off ? ThemeOpacity.off : 1)
        .countsLayout(countsBody)
    }

    private static let space = "segmented-control"
}

extension MacSegmentedControl {
    /// A control whose options each stand for a tag: an option is chosen
    /// when its own tag is the selection.
    public init(
        selection: Binding<String>,
        options: [(tag: String, label: String)]
    ) {
        self.init(
            segments: options.map { option in
                Segment(
                    label: option.label,
                    systemImage: nil,
                    isSelected: option.tag == selection.wrappedValue,
                    choose: { selection.wrappedValue = option.tag }
                )
            }
        )
    }
}
