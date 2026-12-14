package fm.bae.app.core

import fm.bae.app.BaeTestApp
import fm.bae.app.SharedLibraryState
import fm.bae.app.StartingLibraries
import fm.bae.app.TestStorage
import fm.bae.app.session.AppSessionHolder
import kotlinx.coroutines.Deferred
import uniffi.bae_bridge.BridgeBootstrapResult
import uniffi.bae_bridge_settings.BridgeMemberRole

/** The open library's handle, as the app's session holds it. */
private fun openHandle() = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }.appHandle

/** [device] asks to join the app's library in [role] with an invite the app's person makes. */
internal fun askToJoin(
    device: JoiningDevice,
    role: BridgeMemberRole = BridgeMemberRole.MEMBER,
): Deferred<BridgeBootstrapResult> = device.askToJoin(inviteCodeOf(openHandle().settingsArea, role))

/** The app syncs now, so it reads what another device has sent to storage. */
internal fun syncNow() = openHandle().sync().triggerSync()

/** [BaeTestApp] on the run's library, which [SECOND_PERSON] joined as a member. */
class SecondMemberTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries
        get() = StartingLibraries.CopyOf(SharedLibraryState.WithSecondPerson(BridgeMemberRole.MEMBER))
}

/** [BaeTestApp] on the run's library, which [SECOND_PERSON] joined as an admin. */
class SecondAdminTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries
        get() = StartingLibraries.CopyOf(SharedLibraryState.WithSecondPerson(BridgeMemberRole.ADMIN))
}

/** [BaeTestApp] on the run's library, which the app's person restored on [SECOND_DEVICE]. */
class SecondDeviceTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries
        get() = StartingLibraries.CopyOf(SharedLibraryState.WithSecondDevice)
}

/** [BaeTestApp] on the run's library on Dropbox, which the app's person restored on [SECOND_DEVICE]. */
class DropboxSecondDeviceTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries
        get() = StartingLibraries.CopyOf(SharedLibraryState.WithSecondDevice, TestStorage.Dropbox)
}

/** [BaeTestApp] on the run's library on Dropbox, which [SECOND_PERSON] joined as a member. */
class DropboxSecondMemberTestApp : BaeTestApp() {
    override val startingLibraries: StartingLibraries
        get() =
            StartingLibraries.CopyOf(SharedLibraryState.WithSecondPerson(BridgeMemberRole.MEMBER), TestStorage.Dropbox)
}
