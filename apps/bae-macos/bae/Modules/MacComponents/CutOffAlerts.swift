import BaeKit
import BaeKitServices
import BaeKitViews

/// The alerts of cutting a removed device off from the provider.
public enum CutOffAlerts {
    /// The alert that asks about `step`, whose button runs `confirm` for the
    /// step's device when the person says they cut it off, or tries again.
    public static func alert(
        for step: DeviceCutOffStep,
        confirm: @escaping @MainActor (UInt64) -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        switch step {
        case .provider(let device, let instruction, let offersCutOff):
            Self.step(instruction, offersCutOff: offersCutOff) {
                confirm(device)
            }
        case .retry(let device, let reason):
            retry(reason) { confirm(device) }
        }
    }

    /// The step still to do in the provider, `instruction`. When this
    /// person's account holds the library's storage (`offersCutOff`), they say
    /// they did it; otherwise OK.
    public static func step(
        _ instruction: BridgeProviderSignOut,
        offersCutOff: Bool,
        onCutOff: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        let words = MacAlertWords(
            String(localized: "bae will remove the device"),
            message: instruction.text
        )
        guard offersCutOff else {
            return (words, [MacAlertButton(String(localized: "OK"))])
        }
        return (
            words,
            [
                MacAlertButton(
                    String(localized: "I cut off this device"),
                    action: onCutOff
                ),
                MacAlertButton(String(localized: "Not yet"), role: .cancel),
            ]
        )
    }

    /// Why confirming the cut-off changed nothing, with Try again.
    public static func retry(
        _ reason: DeviceCutOffRefusal,
        onRetry: @escaping @MainActor () -> Void
    ) -> (MacAlertWords, [MacAlertButton]) {
        let title: String
        let message: String
        let dismiss: String
        switch reason {
        case .providerRequestRunning:
            title = String(
                localized: "This device is still syncing with the cloud"
            )
            message = String(localized: "Wait for the sync to end.")
            dismiss = String(localized: "Cancel")
        case .deviceNotGone:
            title = String(
                localized: "This device’s removal has not reached this Mac yet"
            )
            message = String(localized: "Try again after the next sync.")
            dismiss = String(localized: "Not yet")
        }
        return (
            MacAlertWords(title, message: message, statesFailure: true),
            [
                MacAlertButton(String(localized: "Try again"), action: onRetry),
                MacAlertButton(dismiss, role: .cancel),
            ]
        )
    }
}
