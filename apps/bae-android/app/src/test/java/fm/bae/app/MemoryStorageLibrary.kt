package fm.bae.app

import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge_sync.BridgeSaveSyncConfig

/** The S3 key every test library's storage and every invite to it carry. */
internal const val TEST_ACCESS_KEY = "test-access"
internal const val TEST_SECRET_KEY = "test-secret"

/**
 * Creates the run's library on [host] with S3 storage in memory, closes it, and returns its id.
 */
internal suspend fun createRunLibrary(host: BridgeHost): String {
    host.createLibrary(RUN_LIBRARY, "UI Test", "UI Test Phone", BridgeLibrarySetup(host)).use { library ->
        val handle = library.open(false)
        try {
            handle.sync().saveSyncConfig(
                BridgeSaveSyncConfig(
                    bucket = "bae-test-library",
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
