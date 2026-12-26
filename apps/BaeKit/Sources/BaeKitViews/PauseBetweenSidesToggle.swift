import BaeKit
import BaeKitServices
import BaeKitStore
import SwiftUI

@MainActor
public struct PauseBetweenSidesToggle: View {
    @CountsBody(PauseBetweenSidesToggle.self)
    private var countsBody
    @Environment(\.commandCount)
    private var commandCount
    @State
    private var action = LatestActionSlot<@MainActor (Bool) -> Void>()

    private let configStore: ConfigStore
    private let setEnabled: @Sendable (Bool) async throws -> Void
    /// Takes the error, not a rendered line: whether a failure is worth showing
    /// at all is core's answer, and the sink is the one place that drops it.
    private let showError: @MainActor (any Error) -> Void

    public init(
        configStore: ConfigStore,
        setEnabled: @escaping @Sendable (Bool) async throws -> Void,
        showError: @escaping @MainActor (any Error) -> Void
    ) {
        self.configStore = configStore
        self.setEnabled = setEnabled
        self.showError = showError
    }

    public var body: some View {
        // swiftlint:disable:next redundant_discardable_let
        let _ = countsBody
        MacRow("Pause between sides and discs") {
            MacSwitch(
                "Pause between sides and discs",
                isOn: configStore.config.pauseBetweenSides,
                set: action.keep(setPauseBetweenSides)
            )
        }
    }

    private func setPauseBetweenSides(_ enabled: Bool) {
        // The write is a durable file replace, awaited off the main thread;
        // the config mirror re-renders once it lands.
        UnansweredCommand.task(counting: commandCount) {
            do {
                try await setEnabled(enabled)
            }
            catch {
                showError(error)
            }
        }
    }
}
