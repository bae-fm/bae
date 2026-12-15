package fm.bae.app

import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge_settings.BridgeInviteAccess
import uniffi.bae_bridge_shared.BridgeCloudProvider

/** The storage a test library syncs with, which the host build keeps in memory. */
sealed interface TestStorage {
    /** The access an invite to a library on this storage gives its person. */
    val inviteAccess: BridgeInviteAccess

    /** What a restore of a library on this storage is given beside its restore code. */
    val restoreCredentials: BridgeS3Credentials?

    /**
     * Signs [host] in to this storage as the library's owner, or as [account], before it opens or brings a library to
     * its device. A sign-in that takes tokens gets them from [tokenServer].
     */
    fun signIn(
        host: BridgeHost,
        tokenServer: DropboxTokenServer,
        account: String? = null,
    )

    /**
     * Creates the run's library on [host], with this storage, and returns its id. The library is closed again, so its
     * first open is the caller's. A sign-in that takes tokens gets them from [tokenServer].
     */
    suspend fun createRunLibrary(
        host: BridgeHost,
        tokenServer: DropboxTokenServer,
    ): String

    /** S3, which a library reaches with a key and which has no accounts. */
    data object S3 : TestStorage {
        override val inviteAccess get() = BridgeInviteAccess.S3AccessKey(TEST_ACCESS_KEY, TEST_SECRET_KEY)
        override val restoreCredentials get() = BridgeS3Credentials(TEST_ACCESS_KEY, TEST_SECRET_KEY)

        override fun signIn(
            host: BridgeHost,
            tokenServer: DropboxTokenServer,
            account: String?,
        ) = Unit

        override suspend fun createRunLibrary(
            host: BridgeHost,
            tokenServer: DropboxTokenServer,
        ): String = fm.bae.app.createRunLibrary(host)
    }

    /**
     * A Dropbox shared folder, where every host built over the same diagnostics reaches it. An invite to a library on
     * it shares the folder with [INVITED_ACCOUNT].
     */
    data object Dropbox : TestStorage {
        override val inviteAccess get() = BridgeInviteAccess.ProviderAccount(INVITED_ACCOUNT)
        override val restoreCredentials: BridgeS3Credentials? get() = null

        override fun signIn(
            host: BridgeHost,
            tokenServer: DropboxTokenServer,
            account: String?,
        ) {
            host.useTestDropbox(tokenServer.origin, account)
        }

        override suspend fun createRunLibrary(
            host: BridgeHost,
            tokenServer: DropboxTokenServer,
        ): String {
            val folder = host.useTestDropbox(tokenServer.origin, null)
            host.createLibrary(RUN_LIBRARY, "UI Test", "UI Test Phone", BridgeLibrarySetup(host)).use { library ->
                val handle = library.open(false)
                try {
                    handle.sync().signIn(BridgeCloudProvider.DROPBOX)
                    handle.sync().setupOauthStorage(folder, null)
                } finally {
                    handle.closeLibrary(null)
                    handle.close()
                }
                return library.libraryId()
            }
        }
    }
}

/**
 * The server a test's Dropbox sign-ins get their tokens from. It starts when the first of them asks for its [origin],
 * so a test on other storage starts none, and runs until it is closed.
 */
class DropboxTokenServer : AutoCloseable {
    private val server = lazy { TestCatalogs(listOf("" to CatalogAnswer.json(TOKENS))) }

    /** The server's `http://host:port`. */
    val origin: String get() = server.value.origin

    override fun close() {
        if (server.isInitialized()) server.value.close()
    }

    private companion object {
        const val TOKENS =
            """{"access_token":"access","refresh_token":"refresh","token_type":"Bearer","expires_in":3600}"""
    }
}

/** The Dropbox account of the person a test invites to a library on Dropbox. */
internal const val INVITED_ACCOUNT = "second.person@example.com"
