package fm.bae.app.core

import fm.bae.app.session.AppSessionHolder
import kotlinx.coroutines.Deferred
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge_settings.BridgeAdminChangePlace
import uniffi.bae_bridge_settings.BridgeAdminChangeState
import uniffi.bae_bridge_settings.BridgeMemberRole

/** The open library's handle, as the app's session holds it. */
private fun openHandle() = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }.appHandle

/** [device] asks to join the app's library in [role] with an invite the app's person makes. */
internal fun askToJoin(
    device: JoiningDevice,
    role: BridgeMemberRole = BridgeMemberRole.MEMBER,
): Deferred<BridgeBootstrapResult> = device.askToJoin(inviteCodeOf(openHandle().settingsArea, role))

/**
 * [SECOND_PERSON] joins the app's library in [role] on [device], and the app has synced them. The approval's finished
 * change is dismissed, so no page shows it.
 */
internal fun InAppRule.addPerson(
    device: JoiningDevice,
    role: BridgeMemberRole = BridgeMemberRole.MEMBER,
) {
    val join = askToJoin(device, role)
    val handle = openHandle()
    answerJoinRequest(handle.settingsArea, handle.sync()) { handle.settingsArea.approveJoinRequest(it) }
    device.finishJoining(join)
    awaitSync()
    waiting {
        val reads = handle.settingsArea.subscribeAdminChanges(BridgeAdminChangePlace.Members)
        try {
            var changes = checkNotNull(reads.next()).changes
            while (changes.any { it.state == BridgeAdminChangeState.Waiting }) {
                changes = checkNotNull(reads.next()).changes
            }
            changes.forEach { handle.settingsArea.acknowledgeAdminChange(it.operation) }
        } finally {
            reads.cancel()
        }
    }
    waitForIdle()
}

/** The app's person restores their library on [device], and the app has synced that device. */
internal fun InAppRule.addOwnDevice(device: JoiningDevice) {
    device.restore(waiting { openHandle().settingsArea.generateRestoreCode().code })
    awaitSync()
}

/** The app syncs now, so it reads what another device has sent to storage. */
internal fun syncNow() = openHandle().sync().triggerSync()
