import BaeKit
import SwiftUI

/// The shared text-field chrome, `.boxed` for grouped cards (`.boxedMultiline`
/// for one that holds several lines) and `.inline` for running text or table
/// cells, with the same padding in every state.
public struct FieldChrome: ViewModifier {
    public enum Style {
        case boxed
        /// The boxed well for text that runs over several lines: it grows
        /// with its text, which sits `ThemeSpace.related` below its top.
        case boxedMultiline
        case inline
    }

    let focused: Bool
    let style: Style
    /// The field holds something that cannot be kept: its edge turns red.
    var invalid = false
    /// An inline field whose picker is open shows its box, with a boxed
    /// field's fill and edge, wherever the pointer and the focus are.
    var open = false

    /// How far an inline field's text sits inside its chrome.
    public static let inlineHorizontalPadding = ThemeSpace.compact
    static let inlineVerticalPadding = ThemeSpace.line
    /// An inline field is at least as tall as the board's, which no spacing
    /// token names.
    static let inlineMinHeight: CGFloat = 22

    @Environment(\.isEnabled)
    private var isEnabled
    @State
    private var hovering = false
    /// Whether this field pushed the I-beam cursor and owes it a pop.
    @State
    private var cursorPushed = false

    public init(
        focused: Bool,
        style: Style,
        invalid: Bool = false,
        open: Bool = false
    ) {
        self.focused = focused
        self.style = style
        self.invalid = invalid
        self.open = open
    }

    public func body(content: Content) -> some View {
        content
            .padding(.horizontal, horizontalPadding)
            .padding(.vertical, verticalPadding)
            .frame(minHeight: minHeight)
            // Round the fill, not a clip: a clip cuts the text off when AppKit
            // remounts the field with a too-short height.
            .background(fill, in: outline)
            .overlay {
                outline
                    .strokeBorder(ring, lineWidth: ringWidth)
            }
            // The glow is a solid ring the boards draw outside the field's
            // edge. It sits behind the fill and is hidden from assistive
            // technology, so it takes no part in the field's layout or frame.
            .background {
                outline
                    .inset(by: -Self.haloWidth)
                    .fill(halo)
                    .allowsHitTesting(false)
                    .accessibilityHidden(true)
            }
            // Assistive technology sees the box and not the glow around it.
            .contentShape(.accessibility, outline)
            .onHover { hovering = $0 }
            .onChange(of: pointed && style == .inline) { _, wantsIBeam in
                // The I-beam covers the inline field's padding too.
                if wantsIBeam, !cursorPushed {
                    NSCursor.iBeam.push()
                    cursorPushed = true
                }
                else if !wantsIBeam, cursorPushed {
                    NSCursor.pop()
                    cursorPushed = false
                }
            }
            .onDisappear {
                if cursorPushed {
                    NSCursor.pop()
                    cursorPushed = false
                }
            }
    }

    /// The pointer is over a field that is on: a field that is off shows no
    /// box for it.
    private var pointed: Bool { hovering && isEnabled }

    /// How far a style's text sits inside its chrome, on each side.
    public static func padding(of style: Style) -> NSSize {
        switch style {
        case .boxed: NSSize(width: ThemeSpace.fieldInset, height: 0)
        case .boxedMultiline:
            NSSize(width: ThemeSpace.fieldInset, height: ThemeSpace.related)
        case .inline:
            NSSize(
                width: inlineHorizontalPadding,
                height: inlineVerticalPadding
            )
        }
    }

    private var minHeight: CGFloat? {
        switch style {
        case .boxed: ThemeSize.field
        case .boxedMultiline: nil
        case .inline: Self.inlineMinHeight
        }
    }

    private var horizontalPadding: CGFloat { Self.padding(of: style).width }

    private var verticalPadding: CGFloat { Self.padding(of: style).height }

    var outline: RoundedRectangle {
        RoundedRectangle(cornerRadius: cornerRadius)
    }

    private var cornerRadius: CGFloat {
        switch style {
        case .boxed, .boxedMultiline: ThemeRadius.field
        case .inline: ThemeRadius.chip
        }
    }

    private var fill: AnyShapeStyle {
        switch style {
        case .boxed, .boxedMultiline:
            AnyShapeStyle(focused ? Theme.fieldHover : Theme.field)
        case .inline:
            if open {
                AnyShapeStyle(Theme.field)
            }
            else if focused {
                AnyShapeStyle(Theme.hover)
            }
            else if pointed {
                AnyShapeStyle(Theme.hover)
            }
            else {
                AnyShapeStyle(Color.clear)
            }
        }
    }

    /// The field's edge: red while it holds something that cannot be kept;
    /// otherwise, for an inline field, the accent while focused; at rest none
    /// in Dark, where the fill already sets a boxed field apart, and a soft
    /// line in Light.
    private var ring: Color {
        switch style {
        case .boxed, .boxedMultiline:
            invalid ? Theme.danger : Theme.fieldEdge
        case .inline:
            open ? Theme.fieldEdge : focused ? Theme.accent : .clear
        }
    }

    private var ringWidth: CGFloat { 1 }

    /// The width of the glow a boxed field draws outside its edge.
    private static let haloWidth: CGFloat = 3

    /// A boxed field's glow outside its edge: red at 35% while it holds
    /// something that cannot be kept, else the accent at 45% while focused.
    private var halo: Color {
        switch style {
        case .boxed, .boxedMultiline:
            if invalid { return Theme.danger.opacity(0.35) }
            return focused ? Theme.accent.opacity(0.45) : .clear
        case .inline:
            return .clear
        }
    }
}
