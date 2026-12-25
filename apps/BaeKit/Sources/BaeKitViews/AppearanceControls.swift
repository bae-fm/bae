import BaeKit
import SwiftUI

/// The appearance controls in settings.
public struct AppearanceControls: View {
    @CountsBody(AppearanceControls.self)
    private var countsBody

    private var preferences = AppearancePreferences()

    public init() {}

    private var themeLabel: Text {
        Text("Theme", tableName: "Appearance", bundle: .baeKit)
    }

    private var toneLabel: Text {
        Text("Tone", tableName: "Appearance", bundle: .baeKit)
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        #if os(macOS)
            MacRow {
                MacPopUpButton(
                    label: themeLabel,
                    selection: preferences.mode,
                    select: { preferences.mode = $0 }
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
                    selection: preferences.tone,
                    select: { preferences.tone = $0 }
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
                MacAccentPicker(
                    selected: preferences.accent,
                    onSelect: { preferences.accent = $0 }
                )
            } label: {
                Text("Accent", tableName: "Appearance", bundle: .baeKit)
            }
        #endif
    }
}

/// The end of the Accent row: the chosen accent's name in secondary text, then
/// a disc of each colour, the chosen one ringed.
public struct MacAccentPicker: View {
    @CountsBody(MacAccentPicker.self)
    private var countsBody

    let selected: AccentChoice
    let onSelect: (AccentChoice) -> Void

    /// Where each disc is, in the picker's own space, for the radio buttons
    /// that assistive technology reads.
    @State
    private var frames: [AccentChoice: CGRect] = [:]

    #if os(macOS)
        private var keyboard = ChoiceKeyboard<AccentChoice>()
    #endif

    public init(
        selected: AccentChoice,
        onSelect: @escaping (AccentChoice) -> Void
    ) {
        self.selected = selected
        self.onSelect = onSelect
    }

    public var body: some View {
        HStack(spacing: ThemeSpace.related + ThemeSpace.compact) {
            Text(verbatim: selected.title)
                .foregroundStyle(Theme.textSecondary)
                .lineLimit(1)
                .fixedSize(horizontal: true, vertical: false)
            HStack(spacing: ThemeSpace.related) {
                ForEach(
                    Array(AccentChoice.allCases.enumerated()),
                    id: \.element
                ) { place, accent in
                    swatch(place, accent)
                }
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
                        bundle: .baeKit
                    ),
                    labels: AccentChoice.allCases.map(\.title),
                    frames: AccentChoice.allCases.map { frames[$0] },
                    selectedIndex: selectedIndex,
                    select: { onSelect(AccentChoice.allCases[$0]) }
                )
            }
        #endif
        .countsLayout(countsBody)
    }

    /// One accent's disc, ringed while it is the chosen one.
    private func swatch(_ place: Int, _ accent: AccentChoice) -> some View {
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
        #if os(macOS)
            .buttonStyle(PlainButtonLook())
            .focusable(false)
            .choiceKeys(
                at: place,
                of: AccentChoice.allCases,
                selected: selected,
                keyboard: keyboard,
                cornerRadius: .infinity,
                choose: { onSelect(AccentChoice.allCases[$0]) }
            )
        #else
            .buttonStyle(.accentPlain)
        #endif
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

    private nonisolated static let space = "accent-picker"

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
            String(localized: "System", table: "Appearance", bundle: .baeKit)
        case .light:
            String(localized: "Light", table: "Appearance", bundle: .baeKit)
        case .dark:
            String(localized: "Dark", table: "Appearance", bundle: .baeKit)
        }
    }
}

extension SurfaceTone {
    /// The words Settings names this choice by.
    public var title: String {
        switch self {
        case .neutral:
            String(localized: "Neutral", table: "Appearance", bundle: .baeKit)
        case .slate:
            String(localized: "Slate", table: "Appearance", bundle: .baeKit)
        case .plum:
            String(localized: "Plum", table: "Appearance", bundle: .baeKit)
        case .midnight:
            String(localized: "Midnight", table: "Appearance", bundle: .baeKit)
        case .forest:
            String(localized: "Forest", table: "Appearance", bundle: .baeKit)
        case .sand:
            String(localized: "Sand", table: "Appearance", bundle: .baeKit)
        }
    }
}

extension AccentChoice {
    /// The words Settings names this choice by.
    public var title: String {
        switch self {
        case .blue:
            String(localized: "Blue", table: "Appearance", bundle: .baeKit)
        case .orchid:
            String(localized: "Orchid", table: "Appearance", bundle: .baeKit)
        case .pink:
            String(localized: "Pink", table: "Appearance", bundle: .baeKit)
        case .lime:
            String(localized: "Lime", table: "Appearance", bundle: .baeKit)
        case .mint:
            String(localized: "Mint", table: "Appearance", bundle: .baeKit)
        case .sky:
            String(localized: "Sky", table: "Appearance", bundle: .baeKit)
        }
    }
}
