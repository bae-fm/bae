package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.settings.InviteAccessInput
import fm.bae.app.ui.settings.cancelInviteParts
import fm.bae.app.ui.settings.inviteCodeParts
import fm.bae.app.ui.settings.inviteFormParts
import fm.bae.app.ui.settings.joinRequestParts
import org.junit.Test
import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteProgress
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_shared.BridgeStorageLocation

/** The shots of the ready android.settings.invite.* boards: inviting a person, from the People and devices page. */
class SettingsInviteShots : BaeBoardShot() {
    /** The invite form for a Dropbox library. */
    @Test
    fun androidSettingsInviteDropbox() =
        shot("android.settings.invite.dropbox") {
            Invite(keyboardUp = true) { InviteForm(sceneDropbox, InviteAccessInput(email = "dan@example.com")) }
        }

    /** The invite form for a OneDrive library. */
    @Test
    fun androidSettingsInviteOnedrive() =
        shot("android.settings.invite.onedrive") {
            Invite(keyboardUp = true) {
                InviteForm(
                    BridgeStorageLocation.OneDrive("drive", "folder", "name@example.com", null),
                    InviteAccessInput(email = "dan@example.com"),
                )
            }
        }

    /** The invite form for a library that a computer keeps: the role and how long the invite lasts. */
    @Test
    fun androidSettingsInviteKeptOn() =
        shot("android.settings.invite.kept-on") {
            Invite { InviteForm(KeptLibrary.storage, InviteAccessInput()) }
        }

    /** The invite form for an S3 library, which asks for the person's access key. */
    @Test
    fun androidSettingsInviteS3() =
        shot("android.settings.invite.s3") {
            Invite(keyboardUp = true) {
                InviteForm(
                    BridgeStorageLocation.S3("my-bucket", "us-east-1", "https://s3.home.lan", null),
                    InviteAccessInput(accessKeyId = "AKIAEXAMPLEKEY", secretAccessKey = "••••••••••••••••"),
                )
            }
        }

    /** The invite form for an S3 library, when the invited person uses this device's own key. */
    @Test
    fun androidSettingsInviteS3OwnKey() =
        shot("android.settings.invite.s3-own-key") {
            Invite {
                InviteForm(
                    BridgeStorageLocation.S3("my-bucket", "us-east-1", "https://s3.home.lan", null),
                    InviteAccessInput().apply { usesOwnKey = true },
                )
            }
        }

    /** The invite's code, to scan or copy, while Dan hasn't asked yet. */
    @Test
    fun androidSettingsInviteCode() =
        shot("android.settings.invite.code") {
            Invite { inviteCodeShot(danInvite(waitingCode)) }
        }

    /** The invite's dialog while this device is offline, so nothing is shared with Dan yet. */
    @Test
    fun androidSettingsInviteNoCodeYet() =
        shot("android.settings.invite.no-code-yet") {
            Invite { inviteCodeShot(danInvite(BridgeInviteShown.WaitingForStorage)) }
        }

    /** The invite's dialog while sync shares the library with Dan. */
    @Test
    fun androidSettingsInviteSharing() =
        shot("android.settings.invite.sharing") {
            Invite { inviteCodeShot(danInvite(BridgeInviteShown.Granting)) }
        }

    /** Dan's request to join, with the number to compare. */
    @Test
    fun androidSettingsInviteRequest() =
        shot("android.settings.invite.request") {
            Invite(invites = listOf(danInvite(waitingCode))) {
                joinRequestParts(name = "Dan", confirmation = "412 778", onApprove = {}, onDecline = {})
            }
        }

    /** Dan joining: his row on the page. */
    @Test
    fun androidSettingsInviteJoining() =
        shot("android.settings.invite.joining") {
            ScreenScene {
                PeoplePageScene(
                    anaAndBen(),
                    invites = listOf(danInvite(BridgeInviteShown.Code("0000 0000", BridgeInviteProgress.Joining("Dan", "D")))),
                )
            }
        }

    /** The question before cancelling Dan's invite. */
    @Test
    fun androidSettingsInviteCancel() =
        shot("android.settings.invite.cancel") {
            Invite(
                invites = listOf(danInvite(waitingCode)),
            ) { cancelInviteParts(danInvite(waitingCode), onConfirm = {}, onDismiss = {}) }
        }
}

@Composable
private fun Invite(
    invites: List<BridgeInvite> = emptyList(),
    keyboardUp: Boolean = false,
    dialog: @Composable () -> DialogParts,
) = InPlaceDialogScene(behind = { PeoplePageScene(anaAndBen(), invites = invites) }, keyboardUp = keyboardUp, dialog = dialog)

@Composable
private fun InviteForm(
    storage: BridgeStorageLocation,
    input: InviteAccessInput,
) = inviteFormParts(storage = storage, error = null, busy = { false }, onCreate = { _, _, _ -> }, onDismiss = {}, input = input)

@Composable
private fun inviteCodeShot(invite: BridgeInvite) =
    inviteCodeParts(
        invite = invite,
        providerName = "Dropbox",
        computerAway = { null },
        error = { null },
        busy = { false },
        onCancelInvite = {},
        onDismiss = {},
    )
