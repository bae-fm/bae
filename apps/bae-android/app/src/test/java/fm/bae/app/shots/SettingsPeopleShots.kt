package fm.bae.app.shots

import fm.bae.app.ui.settings.AddDeviceFace
import fm.bae.app.ui.settings.CutOffStep
import fm.bae.app.ui.settings.addDeviceParts
import fm.bae.app.ui.settings.cutOffRetryParts
import fm.bae.app.ui.settings.signOutParts
import org.junit.Test
import uniffi.bae_bridge_settings.BridgeActiveDevice
import uniffi.bae_bridge_settings.BridgeAddDevice
import uniffi.bae_bridge_settings.BridgeAdminChangeState
import uniffi.bae_bridge_settings.BridgeDeviceCutOff
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeMemberRole
import uniffi.bae_bridge_settings.BridgeProviderSignOut
import uniffi.bae_bridge_settings.BridgeRefusedInvite
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeSharingRefusal

/** The shots of the ready android.settings.people*, person*, devices* and add-device* boards: the pages of People and devices. */
class SettingsPeopleShots : BaeBoardShot() {
    /** People and devices as an admin sees it: Ana's own card, Ben, and Invite. */
    @Test
    fun androidSettingsPeople() =
        shot("android.settings.people") {
            ScreenScene { PeoplePageScene(anaAndBen(), invites = listOf(invitation("another@example.com", waitingCode))) }
        }

    /** People and devices as an admin sees it when Ana has a picture: Remove picture under her Picture row. */
    @Test
    fun androidSettingsPeoplePicture() =
        shot("android.settings.people.picture") {
            ScreenScene {
                PeoplePageScene(anaAndBen(ana(picture = true)), invites = listOf(invitation("another@example.com", waitingCode)))
            }
        }

    /** People and devices as a member sees it: Ben is an admin, and nothing opens or invites. */
    @Test
    fun androidSettingsPeopleMember() =
        shot("android.settings.people.member") {
            ScreenScene { PeoplePageScene(anaAndBen(ana(BridgeMemberRole.MEMBER), ben(BridgeMemberRole.ADMIN)), selfIsAdmin = false) }
        }

    /** Dan, invited, whose invite shows a code waiting for his request. */
    @Test
    fun androidSettingsPeopleInviteListed() =
        shot("android.settings.people.invite-listed") {
            ScreenScene { PeoplePageScene(anaAndBen(), invites = listOf(danInvite(waitingCode))) }
        }

    /** Dan's invite while this phone is offline, so sync can't grant his access yet. */
    @Test
    fun androidSettingsPeopleInviteWaiting() =
        shot("android.settings.people.invite-waiting") {
            ScreenScene { PeoplePageScene(anaAndBen(), invites = listOf(danInvite(BridgeInviteShown.WaitingForStorage))) }
        }

    /** Dan's invite, which Dropbox refused to share for good: a notice in its row's place. */
    @Test
    fun androidSettingsPeopleInviteFailed() =
        shot("android.settings.people.invite-failed") {
            ScreenScene {
                PeoplePageScene(
                    anaAndBen(),
                    refused =
                        listOf(
                            BridgeRefusedInvite(
                                11L,
                                "dan@example.com",
                                "D",
                                BridgeSharingRefusal.INVALID_ADDRESS,
                                "core.invite.refused.invalid_address",
                            ),
                        ),
                )
            }
        }

    /** The open invite of a library that Ana’s Mac keeps, which names no person. */
    @Test
    fun androidSettingsPeopleInviteListedKeptOn() =
        shot("android.settings.people.invite-listed-kept-on") {
            ScreenScene { PeoplePageScene(anaAndBen(ana(devices = anasDevicesWithTheMac)), invites = listOf(openInvite())) }
        }

    /** Ana's page, as another admin sees it, while her Mac keeps the library: no Remove, and why. */
    @Test
    fun androidSettingsPersonKeptOn() =
        shot("android.settings.person.kept-on") {
            ScreenScene { PersonPageScene(anaWhoseMacKeepsTheLibrary(), BridgeMemberRole.MEMBER) }
        }

    /** Ben's page as an admin sees it: his role with Make admin, Remove from library, his device. */
    @Test
    fun androidSettingsPerson() = shot("android.settings.person") { ScreenScene { PersonPageScene(ben(), BridgeMemberRole.ADMIN) } }

    /** Ben's page on an S3 library: the access key he was given, under the card. */
    @Test
    fun androidSettingsPersonS3() =
        shot("android.settings.person.s3") { ScreenScene { PersonPageScene(benOnS3(), BridgeMemberRole.ADMIN) } }

    /** Ben's page when he is an admin: his role with Make member. */
    @Test
    fun androidSettingsPersonAdmin() =
        shot("android.settings.person.admin") { ScreenScene { PersonPageScene(ben(BridgeMemberRole.ADMIN), BridgeMemberRole.MEMBER) } }

    /** Ben's page while his promotion waits for sync: the change's box above his role, still Member. */
    @Test
    fun androidSettingsPersonMakeAdminWaiting() =
        shot("android.settings.person.make-admin-waiting") {
            ScreenScene { PersonPageScene(ben(), BridgeMemberRole.ADMIN, listOf(makeBenAdmin(BridgeAdminChangeState.Waiting))) }
        }

    /** Ben's page once the library has the promotion: the box says Done with Dismiss, and his role is Admin. */
    @Test
    fun androidSettingsPersonMakeAdminDone() =
        shot("android.settings.person.make-admin-done") {
            ScreenScene {
                PersonPageScene(
                    ben(BridgeMemberRole.ADMIN),
                    BridgeMemberRole.MEMBER,
                    listOf(makeBenAdmin(BridgeAdminChangeState.Done)),
                )
            }
        }

    /** Ana's own devices: this phone, her laptop, Add device, and her removed devices. */
    @Test
    fun androidSettingsDevices() =
        shot("android.settings.devices") { ScreenScene { DevicesPageScene(ana(formerDevices = removedDevices)) } }

    /** Ana's own devices, one of them the Mac that keeps the library. */
    @Test
    fun androidSettingsDevicesKeptOn() =
        shot("android.settings.devices.kept-on") {
            ScreenScene { DevicesPageScene(ana(devices = anasDevicesWithTheMac, formerDevices = removedDevices)) }
        }

    /** A device of the person's is removed: where to cut it off at the provider, with I cut off this device. */
    @Test
    fun androidSettingsDevicesCutOff() =
        shot("android.settings.devices.cut-off") {
            InPlaceDialogScene(behind = { DevicesPageScene(ana()) }) {
                signOutParts(CutOffStep(CUT_OFF_DEVICE, dropboxSignOut, offersCutOff = true), onConfirm = {}, onDismiss = {})
            }
        }

    /** Someone else's device is removed: the same instruction, with Close and no cut-off to confirm. */
    @Test
    fun androidSettingsDevicesCutOffOther() =
        shot("android.settings.devices.cut-off-other") {
            InPlaceDialogScene(behind = { DevicesPageScene(ana()) }) {
                signOutParts(CutOffStep(CUT_OFF_DEVICE, dropboxSignOut, offersCutOff = false), onConfirm = {}, onDismiss = {})
            }
        }

    /** The removal of a device hasn't reached this device yet. */
    @Test
    fun androidSettingsDevicesCutOffNotHere() =
        shot("android.settings.devices.cut-off-not-here") {
            InPlaceDialogScene(behind = { DevicesPageScene(ana()) }) {
                cutOffRetryParts(BridgeDeviceCutOff.DEVICE_NOT_GONE, onTryAgain = {}, onDismiss = {})
            }
        }

    /** The cut-off was refused because this device is still syncing. */
    @Test
    fun androidSettingsDevicesCutOffRunning() =
        shot("android.settings.devices.cut-off-running") {
            InPlaceDialogScene(behind = { DevicesPageScene(ana()) }) {
                cutOffRetryParts(BridgeDeviceCutOff.PROVIDER_REQUEST_RUNNING, onTryAgain = {}, onDismiss = {})
            }
        }

    /** Add device showing the code to scan or type on the new device. */
    @Test
    fun androidSettingsAddDevice() =
        shot("android.settings.add-device") {
            InPlaceDialogScene(behind = { DevicesPageScene(ana()) }) {
                addDeviceParts(
                    adding = { addingDevice },
                    computerAway = { null },
                    face = { AddDeviceFace.Code },
                    error = { null },
                    onApprove = {},
                    onDecline = {},
                    onDismiss = {},
                )
            }
        }

    /** Add device while Ana’s Mac, which keeps the library, does not answer: the code over what it waits for. */
    @Test
    fun androidSettingsAddDeviceNoAnswer() =
        shot("android.settings.add-device.no-answer") {
            InPlaceDialogScene(behind = { DevicesPageScene(ana(devices = anasDevicesWithTheMac)) }) {
                addDeviceParts(
                    adding = { addingDevice },
                    computerAway = { KeptLibrary.COMPUTER },
                    face = { AddDeviceFace.Code },
                    error = { null },
                    onApprove = {},
                    onDecline = {},
                    onDismiss = {},
                )
            }
        }

    /** Add device after the new device joined: the tablet is in the list. */
    @Test
    fun androidSettingsAddDeviceAdded() =
        shot("android.settings.add-device.added") {
            val tablet = BridgeActiveDevice(6uL, "Tablet", isSelf = false, keepsLibrary = false, canRemove = true)
            InPlaceDialogScene(behind = { DevicesPageScene(ana(devices = ana().membership.activeDevices + tablet)) }) {
                addDeviceParts(
                    adding = { null },
                    computerAway = { null },
                    face = { AddDeviceFace.Added("Tablet") },
                    error = { null },
                    onApprove = {},
                    onDecline = {},
                    onDismiss = {},
                )
            }
        }

    /** Add device after its code ended: the sheet says so and what to do. */
    @Test
    fun androidSettingsAddDeviceEnded() =
        shot("android.settings.add-device.ended") {
            InPlaceDialogScene(behind = { DevicesPageScene(ana()) }) {
                addDeviceParts(
                    adding = { null },
                    computerAway = { null },
                    face = { AddDeviceFace.Expired },
                    error = { null },
                    onApprove = {},
                    onDecline = {},
                    onDismiss = {},
                )
            }
        }

    /** The request of a new device to join, with the number to compare. */
    @Test
    fun androidSettingsAddDeviceRequest() =
        shot("android.settings.add-device.request") {
            InPlaceDialogScene(behind = { DevicesPageScene(ana()) }) {
                addDeviceParts(
                    adding = { null },
                    computerAway = { null },
                    face = { AddDeviceFace.Request("Tablet", "412 778") },
                    error = { null },
                    onApprove = {},
                    onDecline = {},
                    onDismiss = {},
                )
            }
        }
}

private const val CUT_OFF_DEVICE = 5uL

private val dropboxSignOut = BridgeProviderSignOut.RemoveAppAccess(BridgeCloudProvider.DROPBOX)

private val addingDevice =
    BridgeAddDevice(
        id = "6f1f0ab0-0000-4000-8000-000000000001",
        code = "CVP1 ABCD EFGH IJKL MNOP QRST UVWX YZ23 4567 ABCD EFGH IJKL MNOP QRST UVWX YZ23 4567",
        qrText = "CVP1-ABCDEFGHIJKLMNOPQRSTUVWXYZ234567ABCDEFGHIJKLMNOPQRSTUVWXYZ234567",
    )
