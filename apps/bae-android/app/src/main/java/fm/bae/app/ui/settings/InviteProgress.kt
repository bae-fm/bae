package fm.bae.app.ui.settings

import uniffi.bae_bridge_settings.BridgeInvite
import uniffi.bae_bridge_settings.BridgeInviteProgress
import uniffi.bae_bridge_settings.BridgeInviteShown
import uniffi.bae_bridge_settings.BridgeJoinRequest

/** The invite's request waiting for the admin to approve or decline; null otherwise. */
internal val BridgeInvite.requestToDecide: BridgeJoinRequest?
    get() = ((shown as? BridgeInviteShown.Code)?.progress as? BridgeInviteProgress.Deciding)?.request
