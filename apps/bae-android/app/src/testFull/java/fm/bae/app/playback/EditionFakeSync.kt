package fm.bae.app.playback

import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_sync.BridgeStorageFolder
import uniffi.bae_bridge_sync.BridgeStorageSetup
import uniffi.bae_bridge_sync.BridgeStorageSetupRun
import uniffi.bae_bridge_sync.BridgeSync
import uniffi.bae_bridge_sync.NoHandle

/** The sync calls only the full edition's bridge has (its cloud provider sign-in), which no test fakes. */
internal abstract class EditionFakeSync : BridgeSync(NoHandle) {
    override suspend fun createOnedriveFolder(
        parent: BridgeStorageLocation,
        name: String,
    ): BridgeStorageFolder = unfaked("createOnedriveFolder")

    override suspend fun createDropboxSharedFolder(name: String): BridgeStorageFolder = unfaked("createDropboxSharedFolder")

    override suspend fun dropboxSharedFolders(): List<BridgeStorageFolder> = unfaked("dropboxSharedFolders")

    override suspend fun onedriveFolders(parent: BridgeStorageLocation): List<BridgeStorageFolder> = unfaked("onedriveFolders")

    override suspend fun onedriveRoot(): BridgeStorageFolder = unfaked("onedriveRoot")

    override suspend fun setupOauthStorage(
        location: BridgeStorageLocation,
        setup: BridgeStorageSetupRun?,
    ): BridgeStorageSetup = unfaked("setupOauthStorage")

    override suspend fun signIn(provider: BridgeCloudProvider) {
        unfaked("signIn")
    }

    override suspend fun signInAgain(setup: BridgeStorageSetupRun?): BridgeStorageSetup = unfaked("signInAgain")
}
