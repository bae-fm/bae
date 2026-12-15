package fm.bae.app.ui.settings

import fm.bae.app.session.OpenLibrary
import uniffi.bae_bridge_settings.BridgeDeviceCutOff

internal fun remove(
    model: MembersModel,
    session: OpenLibrary,
    dialogs: MembersDialogs,
    removal: PendingRemoval,
) {
    when (removal) {
        is PendingRemoval.Person -> {
            model.perform("remove a person") { session.appHandle.settingsArea.removeMember(removal.member.id) }
        }

        is PendingRemoval.Device -> {
            model.perform("remove a device") {
                val removed = session.appHandle.settingsArea.removeDevice(removal.device.id)
                dialogs.signOut = removed.instruction?.let { CutOffStep(removal.device.id, it, removed.offersCutOff) }
            }
        }
    }
}

/** Tell the library the person cut a removed device off at the provider. */
internal fun confirmCutOff(
    model: MembersModel,
    session: OpenLibrary,
    dialogs: MembersDialogs,
    device: ULong,
) {
    model.perform("confirm a device cut off") {
        val outcome = session.appHandle.settingsArea.confirmDeviceCutOff(device)
        when (outcome) {
            BridgeDeviceCutOff.CONFIRMED -> {}

            BridgeDeviceCutOff.PROVIDER_REQUEST_RUNNING,
            BridgeDeviceCutOff.DEVICE_NOT_GONE,
            -> {
                dialogs.cutOffRetry = CutOffRetry(device, outcome)
            }
        }
    }
}
