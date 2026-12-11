import BaeKit
import BaeKitViews
import SwiftUI

/// The short words macOS shows under the pointer after it rests on a
/// control: SwiftUI's `.help` on the control. `showing` draws those words
/// under the control in place of the system's tag, which a shot cannot
/// capture.
public struct MacHelpTag<Content: View>: View {
    @CountsBody(MacHelpTag.self)
    private var countsBody

    let text: String
    var showing = false
    @ViewBuilder
    let content: () -> Content

    public init(
        text: String,
        showing: Bool = false,
        @ViewBuilder content: @escaping () -> Content
    ) {
        self.text = text
        self.showing = showing
        self.content = content
    }

    /// How far in from the control's left edge the tag's corner sits.
    private static var inset: CGFloat { 10 }
    /// The gap between the control and the tag.
    private static var gap: CGFloat { 6 }

    public var body: some View {
        Group {
            if showing {
                // VoiceOver reads the system's tag with its control. The drawn
                // tag hangs below the row, so left alone it reads by position,
                // after whatever sits beside the control. One container reads
                // the control and then its tag.
                tagged.accessibilityElement(children: .contain)
            }
            else {
                tagged
            }
        }
        .countsLayout(countsBody)
    }

    private var tagged: some View {
        content()
            .help(text)
            .overlay(alignment: .bottomLeading) {
                if showing {
                    // A line along the control's bottom edge, which the tag
                    // hangs from.
                    Color.clear
                        .frame(height: 0)
                        .overlay(alignment: .topLeading) {
                            tag
                                .padding(.leading, Self.inset)
                                .padding(.top, Self.gap)
                        }
                }
            }
    }

    private var tag: some View {
        Text(text)
            .themeText(.cell)
            .foregroundStyle(Theme.textPrimary)
            .lineLimit(1)
            .fixedSize()
            .padding(.vertical, ThemeSpace.line)
            .padding(.horizontal, ThemeSpace.compact)
            .background {
                // The board's shadow is 0 4px 12px.
                ShadowedFace(
                    cornerRadius: ThemeRadius.chip,
                    blur: 12,
                    offset: 4
                )
            }
            .overlay {
                RoundedRectangle(cornerRadius: ThemeRadius.chip)
                    .strokeBorder(Theme.hairlineStrong, lineWidth: 1)
            }
            .allowsHitTesting(false)
    }
}
