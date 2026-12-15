package fm.bae.app

import uniffi.bae_bridge.BridgeHostInterface
import uniffi.bae_bridge_sync.BridgeStorageSetup
import uniffi.bae_bridge_sync.BridgeStorageSetupRun
import uniffi.bae_bridge_sync.BridgeSyncInterface

/**
 * Sign-in to the account providers (Dropbox, OneDrive), named without
 * referencing the OAuth bridge bindings. Those bindings exist only in the
 * `full` edition; its implementation `OAuthSignIn` in `src/full` is the one
 * thing that imports them. Each edition's `loadOAuthProviders`, in the
 * `oauth` package of its source set, gives the sign-in it ships. The `baeium`
 * (S3-only) edition compiles against bindings without them, so it has no
 * implementation and its loader returns null: shared code holds an
 * `OAuthProviders?`, and in baeium no account provider is offered or can be
 * asked for.
 */
interface OAuthProviders {
    /**
     * Register the app's client ids, and the Custom Tab sign-in coven presents
     * when a provider needs the person to sign in, with [host]. Call at launch.
     */
    fun register(host: BridgeHostInterface)

    /**
     * Sign in again to the open library's provider when its sync asks, with the
     * access its location needs, and reconnect that location, each step written into [setup]'s stream.
     */
    suspend fun signInAgain(
        sync: BridgeSyncInterface,
        setup: BridgeStorageSetupRun,
    ): BridgeStorageSetup
}
