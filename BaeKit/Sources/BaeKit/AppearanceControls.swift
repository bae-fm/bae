import SwiftUI

/// The appearance controls in settings.
public struct AppearanceControls: View {
    private var preferences = AppearancePreferences()

    public init() {}

    private var themeLabel: Text {
        Text("Theme", tableName: "Appearance", bundle: .module)
    }

    private var toneLabel: Text {
        Text("Tone", tableName: "Appearance", bundle: .module)
    }

    private var accentLabel: Text {
        Text("Accent", tableName: "Appearance", bundle: .module)
    }

    public var body: some View {
        #if os(macOS)
            MacRow {
                MacPopUpButton(
                    label: themeLabel,
                    selection: preferences.$mode
                ) {
                    for mode in AppearanceMode.allCases {
                        MacPopUpOption(verbatim: mode.title, value: mode)
                    }
                }
            } label: {
                themeLabel
            }

            MacRow {
                MacPopUpButton(
                    label: toneLabel,
                    selection: preferences.$tone
                ) {
                    for tone in SurfaceTone.allCases {
                        MacPopUpOption(verbatim: tone.title, value: tone)
                    }
                }
            } label: {
                toneLabel
            }
        #else
            Picker(selection: preferences.$mode) {
                ForEach(AppearanceMode.allCases, id: \.self) { mode in
                    Text(mode.title).tag(mode)
                }
            } label: {
                themeLabel
            }

            Picker(selection: preferences.$tone) {
                ForEach(SurfaceTone.allCases, id: \.self) { tone in
                    Text(tone.title).tag(tone)
                }
            } label: {
                toneLabel
            }
        #endif

        #if os(macOS)
            MacRow {
                HStack(spacing: ThemeSpace.group) {
                    // The name is the control's value, as a pop-up shows
                    // its value beside its button. VoiceOver reads the
                    // swatches as the Accent radio group, so it skips the
                    // name.
                    Text(verbatim: preferences.accent.title)
                        .foregroundStyle(Theme.textSecondary)
                        .lineLimit(1)
                        .fixedSize(horizontal: true, vertical: false)
                        .accessibilityHidden(true)
                    MacAccentPicker(
                        selected: preferences.accent,
                        onSelect: { preferences.accent = $0 }
                    )
                }
            } label: {
                accentLabel
            }
        #else
            HStack(alignment: .center, spacing: ThemeSpace.group) {
                VStack(alignment: .leading, spacing: ThemeSpace.inline) {
                    accentLabel
                    Text(preferences.accent.title)
                        .themeText(.detail)
                        .foregroundStyle(Theme.textSecondary)
                }
                Spacer(minLength: 0)
                MacAccentPicker(
                    selected: preferences.accent,
                    onSelect: { preferences.accent = $0 }
                )
            }
        #endif
    }
}

/// The accent swatches at the end of the Accent row: a disc of each colour,
/// the chosen one ringed.
public struct MacAccentPicker: View {
    let selected: AccentChoice
    let onSelect: (AccentChoice) -> Void

    /// Where each disc is, in the picker's own space, for the radio buttons
    /// that assistive technology reads.
    @State
    private var frames: [AccentChoice: CGRect] = [:]

    public init(
        selected: AccentChoice,
        onSelect: @escaping (AccentChoice) -> Void
    ) {
        self.selected = selected
        self.onSelect = onSelect
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.related) {
            ForEach(AccentChoice.allCases, id: \.self) { accent in
                swatch(accent)
            }
        }
        .coordinateSpace(.named(Self.space))
        #if os(macOS)
            // Assistive technology reads the swatches as the radio group
            // they are, one radio button for each accent, each where its
            // disc is.
            .accessibilityHidden(true)
            .overlay {
                MacRadioGroupAccessibility(
                    groupLabel: String(
                        localized: "Accent",
                        table: "Appearance",
                        bundle: .module
                    ),
                    labels: AccentChoice.allCases.map(\.title),
                    frames: AccentChoice.allCases.map { frames[$0] },
                    selectedIndex: selectedIndex,
                    select: { onSelect(AccentChoice.allCases[$0]) }
                )
            }
        #endif
    }

    /// One accent's disc, ringed while it is the chosen one.
    private func swatch(_ accent: AccentChoice) -> some View {
        let chosen = selected == accent
        return Button {
            onSelect(accent)
        } label: {
            Circle()
                .fill(accent.colors.fill)
                .frame(width: Self.swatchSize, height: Self.swatchSize)
                .onGeometryChange(for: CGRect.self) {
                    $0.frame(in: .named(Self.space))
                } action: {
                    frames[accent] = $0
                }
                .overlay {
                    if chosen {
                        // A gap of the surface, then the ring.
                        Circle()
                            .stroke(
                                Theme.textPrimary,
                                lineWidth: Self.ringWidth
                            )
                            .frame(
                                width: Self.swatchSize + 2 * Self.ringOffset,
                                height: Self.swatchSize + 2 * Self.ringOffset
                            )
                    }
                }
                // The press target runs past the disc, up to its neighbours.
                .contentShape(Circle().inset(by: -ThemeSpace.compact / 2))
        }
        .buttonStyle(.accentPlain)
        .accessibilityLabel(accent.title)
        .accessibilityAddTraits(chosen ? .isSelected : [])
        .help(accent.title)
    }

    #if os(macOS)
        /// The chosen accent's place among the swatches.
        private var selectedIndex: Int {
            guard let index = AccentChoice.allCases.firstIndex(of: selected)
            else {
                preconditionFailure("every accent is one of the swatches")
            }
            return index
        }
    #endif

    private static let space = "accent-picker"

    private static let swatchSize: CGFloat = 18
    private static let ringWidth: CGFloat = 1.5
    /// From a disc's edge to the middle of its ring: the 2 pt gap and half the
    /// ring's own width.
    private static let ringOffset: CGFloat = 2 + ringWidth / 2
}

extension AppearanceMode {
    /// The words Settings names this choice by.
    public var title: String {
        switch self {
        case .system:
            String(localized: "System", table: "Appearance", bundle: .module)
        case .light:
            String(localized: "Light", table: "Appearance", bundle: .module)
        case .dark:
            String(localized: "Dark", table: "Appearance", bundle: .module)
        }
    }
}

extension SurfaceTone {
    /// The words Settings names this choice by.
    public var title: String {
        switch self {
        case .neutral:
            String(localized: "Neutral", table: "Appearance", bundle: .module)
        case .slate:
            String(localized: "Slate", table: "Appearance", bundle: .module)
        case .plum:
            String(localized: "Plum", table: "Appearance", bundle: .module)
        case .midnight:
            String(localized: "Midnight", table: "Appearance", bundle: .module)
        case .forest:
            String(localized: "Forest", table: "Appearance", bundle: .module)
        case .sand:
            String(localized: "Sand", table: "Appearance", bundle: .module)
        }
    }
}

extension AccentChoice {
    /// The words Settings names this choice by.
    public var title: String {
        switch self {
        case .blue:
            String(localized: "Blue", table: "Appearance", bundle: .module)
        case .orchid:
            String(localized: "Orchid", table: "Appearance", bundle: .module)
        case .pink:
            String(localized: "Pink", table: "Appearance", bundle: .module)
        case .lime:
            String(localized: "Lime", table: "Appearance", bundle: .module)
        case .mint:
            String(localized: "Mint", table: "Appearance", bundle: .module)
        case .sky:
            String(localized: "Sky", table: "Appearance", bundle: .module)
        }
    }
}
