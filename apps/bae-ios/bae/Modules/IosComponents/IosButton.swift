import BaeKit
import BaeKitViews
import SwiftUI

/// A button, as the design system's `IosButton` draws one: `filled`, a
/// capsule in the primary button pink for the screen's one primary action;
/// `neutral`, words alone in the text colour, for a secondary action beside a
/// button with colour (`neutralOnStage`: in the stage's white, on the image
/// viewer's dark stage); `plain`, the accent's words alone, with no coloured
/// button beside it; `tinted`, the accent on its tint, for an action that
/// stands alone.
/// `icon`, an SF Symbol, leads the words. `destructive` draws its words in
/// red, on danger's tint unless it is plain,
/// `large` at a field's height across its space, and `off` dims it while it
/// can't run.
public struct IosButton: View {
    @CountsBody(IosButton.self)
    private var countsBody

    public enum Kind {
        case filled
        case tinted
        case plain
        case neutral
        case neutralOnStage

        /// Whether the button draws its words alone, with no capsule.
        var isWordsAlone: Bool {
            switch self {
            case .plain, .neutral, .neutralOnStage: true
            case .filled, .tinted: false
            }
        }
    }

    private let label: Text
    private let icon: String?
    private let kind: Kind
    private let isDestructive: Bool
    private let isLarge: Bool
    private let isOff: Bool
    private let action: () -> Void

    public init(
        _ label: Text,
        icon: String? = nil,
        kind: Kind = .filled,
        destructive: Bool = false,
        large: Bool = false,
        off: Bool = false,
        action: @escaping () -> Void
    ) {
        self.label = label
        self.icon = icon
        self.kind = kind
        self.isDestructive = destructive
        self.isLarge = large
        self.isOff = off
        self.action = action
    }

    public var body: some View {
        Button(action: action) {
            if let icon {
                IosButtonLabel(label, icon: icon)
            }
            else {
                label
            }
        }
        .iosButtonStyle(kind, destructive: isDestructive, large: isLarge)
        .disabled(isOff)
        .compositingGroup()
        .opacity(isOff ? ThemeOpacity.off : 1)
        .countsLayout(countsBody)
    }
}

/// An `IosButton`'s words and icon, also for a control
/// that takes the button's look without being one, such as a share link.
public struct IosButtonLabel: View {
    @CountsBody(IosButtonLabel.self)
    private var countsBody

    private let label: Text
    private let icon: String

    public init(_ label: Text, icon: String) {
        self.label = label
        self.icon = icon
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.compact) {
            Image(systemName: icon)
                .themeIcon(.medium)
                .accessibilityHidden(true)
            label
        }
        .countsLayout(countsBody)
    }
}

extension View {
    /// This control in an `IosButton`'s look of `kind`.
    public func iosButtonStyle(
        _ kind: IosButton.Kind,
        destructive: Bool = false,
        large: Bool = false
    ) -> some View {
        buttonStyle(IosButtonStyle(kind: kind, isDestructive: destructive, isLarge: large))
    }
}

private struct IosButtonStyle: ButtonStyle {
    let kind: IosButton.Kind
    let isDestructive: Bool
    let isLarge: Bool

    @Environment(\.accentChoice)
    private var accent

    /// A button's least height, as UIKit's medium button draws it.
    private static let height: CGFloat = 34

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .themeText(font)
            .lineLimit(1)
            .multilineTextAlignment(.center)
            .foregroundStyle(words)
            .padding(.horizontal, kind.isWordsAlone ? 0 : ThemeSpace.edge)
            .frame(
                maxWidth: isLarge ? .infinity : nil,
                minHeight: minHeight
            )
            .background(fill, in: Capsule())
            .contentShape(Capsule())
            .opacity(configuration.isPressed ? ThemeOpacity.dimmed : 1)
    }

    /// Words alone are body text, unless the button is large; a capsule's
    /// words are the headline's.
    private var font: ThemeText {
        kind.isWordsAlone && !isLarge ? .body : .heading
    }

    private var minHeight: CGFloat {
        isLarge ? ThemeSize.field : Self.height
    }

    private var words: AnyShapeStyle {
        if isDestructive { return AnyShapeStyle(Theme.danger) }
        return switch kind {
        case .filled: AnyShapeStyle(Theme.onFill)
        case .tinted, .plain: AnyShapeStyle(Theme.accent)
        case .neutral: AnyShapeStyle(Theme.textPrimary)
        case .neutralOnStage: AnyShapeStyle(Theme.onFill)
        }
    }

    private var fill: AnyShapeStyle {
        switch kind {
        case .filled where isDestructive, .tinted where isDestructive:
            AnyShapeStyle(StatusTone.danger.fill)
        case .filled: AnyShapeStyle(accent.buttonColor)
        case .tinted: AnyShapeStyle(Theme.accentSoft)
        case .plain, .neutral, .neutralOnStage: AnyShapeStyle(Color.clear)
        }
    }
}
