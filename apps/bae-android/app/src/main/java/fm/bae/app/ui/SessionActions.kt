package fm.bae.app.ui

import fm.bae.app.OAuthProviders
import uniffi.bae_bridge.BridgeLibrary
import uniffi.bae_bridge_shared.BridgeMessage
import uniffi.bae_bridge_shared.BridgeStoredAt

/** What screens inside an open library ask of the app around it. */
class SessionActions(
    /** The provider sign-in this edition ships, null when it ships none. */
    val oauthProviders: OAuthProviders?,
    val switchLibrary: (BridgeLibrary) -> Unit,
    /** Reset the open library's copy `from` where it is stored, once the person accepted the reset's warning. */
    val resetDevice: (from: BridgeStoredAt) -> Unit,
    /**
     * Close the open library and ask for the person's restore code to restore it over this copy; the screen says
     * `warning`, what the restore does to the copy.
     */
    val restoreFromCode: (warning: BridgeMessage) -> Unit,
    /**
     * Close the open library for the list of this device's libraries, where it is removed; the list
     * asks to remove it at once when given the open library's listing.
     */
    val leaveLibrary: (askToRemove: BridgeLibrary?) -> Unit,
    /** List this device's libraries again, after the last listing failed. */
    val reloadLibraries: () -> Unit,
)
