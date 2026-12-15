package fm.bae.app

import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge_sync.BridgeSaveSyncConfig

/** The S3 key every test library's storage and every invite to it carry. */
internal const val TEST_ACCESS_KEY = "test-access"
internal const val TEST_SECRET_KEY = "test-secret"

/**
 * Create a library on [host] for [creator] and [device], whose storage is S3 in [bucket], and return its id. The host
 * keeps the storage in memory, as the phones' build on this machine does (bae-bridge/build-android-host.sh), and every
 * host built over the same diagnostics reaches it. The library is closed again, so its first open is the caller's.
 */
internal suspend fun createLibraryOnMemoryStorage(
    host: BridgeHost,
    creator: String,
    device: String,
    bucket: String,
    name: String? = null,
): String {
    host.createLibrary(name, creator, device, BridgeLibrarySetup(host)).use { library ->
        val handle = library.open(false)
        try {
            handle.sync().saveSyncConfig(
                BridgeSaveSyncConfig(
                    bucket = bucket,
                    region = "us-east-1",
                    endpoint = null,
                    accessKey = TEST_ACCESS_KEY,
                    secretKey = TEST_SECRET_KEY,
                    profile = null,
                ),
                null,
            )
        } finally {
            handle.closeLibrary(null)
            handle.close()
        }
        return library.libraryId()
    }
}
