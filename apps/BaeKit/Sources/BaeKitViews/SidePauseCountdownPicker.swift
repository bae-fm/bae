import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

/// Resume automatically, under the pause-between-sides toggle: whether a side
/// or disc pause ends on its own (Never, or after a length of time). With
/// pausing between sides off there is no pause to count down, so the row shows
/// dimmed and does nothing.
@MainActor
public struct SidePauseCountdownPicker: View {
    @CountsBody(SidePauseCountdownPicker.self)
    private var countsBody

    private let configStore: ConfigStore
    private let setCountdown:
        @Sendable (BridgeSidePauseCountdown) async throws -> Void
    /// Takes the error, not a rendered line, like `PauseBetweenSidesToggle`.
    private let showError: @MainActor (any Error) -> Void

    public init(
        configStore: ConfigStore,
        setCountdown:
            @escaping @Sendable (BridgeSidePauseCountdown) async throws -> Void,
        showError: @escaping @MainActor (any Error) -> Void
    ) {
        self.configStore = configStore
        self.setCountdown = setCountdown
        self.showError = showError
    }

    /// Whether the picker takes input for `config`: only while pausing
    /// between sides is on.
    public static func isEnabled(for config: Config) -> Bool {
        config.pauseBetweenSides
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        #if os(macOS)
            MacRow("Resume automatically") {
                let choice = binding
                MacPopUpButton(
                    "Resume automatically",
                    selection: choice.wrappedValue,
                    select: { choice.wrappedValue = $0 }
                ) {
                    for choice in BridgeSidePauseCountdown.offered {
                        MacPopUpOption(
                            verbatim: choice.title,
                            value: choice
                        )
                    }
                }
            }
            .nested()
            .disabled(!Self.isEnabled(for: configStore.config))
        #else
            Picker("Resume automatically", selection: binding) {
                ForEach(BridgeSidePauseCountdown.offered, id: \.self) {
                    choice in
                    Text(choice.title).tag(choice)
                }
            }
            .disabled(!Self.isEnabled(for: configStore.config))
        #endif
    }

    private var binding: Binding<BridgeSidePauseCountdown> {
        Binding(
            get: { configStore.config.sidePauseCountdown },
            set: { countdown in
                // The write is a durable file replace, awaited off the main
                // thread; the config mirror re-renders once it lands.
                Task {
                    do {
                        try await setCountdown(countdown)
                    }
                    catch {
                        showError(error)
                    }
                }
            }
        )
    }
}

extension BridgeSidePauseCountdown {
    /// Every choice, in the order settings offer them.
    public static let offered: [BridgeSidePauseCountdown] = [
        .off, .seconds5, .seconds15, .seconds30, .seconds45, .seconds60,
    ]

    /// The choice in words: Never, or After and its length, from the app's
    /// own string catalog.
    public var title: String {
        guard let seconds else {
            return String(localized: "Never")
        }
        return String(localized: "After \(Self.label(seconds: seconds))")
    }

    /// How long the pause lasts, or `nil` when it waits for Play.
    public var seconds: Int? {
        switch self {
        case .off: nil
        case .seconds5: 5
        case .seconds15: 15
        case .seconds30: 30
        case .seconds45: 45
        case .seconds60: 60
        }
    }

    /// A length in words for the current locale ("5 seconds"), from
    /// Foundation's duration formatter, so every locale gets its own plural.
    public static func label(seconds: Int, locale: Locale = .current) -> String
    {
        Duration.seconds(seconds)
            .formatted(
                .units(allowed: [.seconds], width: .wide).locale(locale)
            )
    }
}
