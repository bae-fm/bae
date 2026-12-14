package fm.bae.app

import uniffi.bae_bridge.BridgeHost
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeS3Credentials
import uniffi.bae_bridge_settings.BridgeInviteAccess
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeStorageLocation

/** The storage a test library syncs with, which the host build keeps in memory. */
internal sealed interface TestStorage {
    /** The access an invite to a library on this storage gives its person. */
    val inviteAccess: BridgeInviteAccess

    /** What a restore of a library on this storage is given beside its restore code. */
    val restoreCredentials: BridgeS3Credentials?

    /**
     * Signs [host] in to this storage as the library's owner, or as [account], before it brings a library to its
     * device.
     */
    fun signIn(
        host: BridgeHost,
        account: String?,
    )

    /** S3, which a library reaches with a key and which has no accounts. */
    data object S3 : TestStorage {
        override val inviteAccess get() = BridgeInviteAccess.S3AccessKey(TEST_ACCESS_KEY, TEST_SECRET_KEY)
        override val restoreCredentials get() = BridgeS3Credentials(TEST_ACCESS_KEY, TEST_SECRET_KEY)

        override fun signIn(
            host: BridgeHost,
            account: String?,
        ) = Unit
    }

    /** The folder of [dropbox]. An invite to a library on it shares the folder with [INVITED_ACCOUNT]. */
    class Dropbox(
        private val dropbox: TestDropbox,
    ) : TestStorage {
        override val inviteAccess get() = BridgeInviteAccess.ProviderAccount(INVITED_ACCOUNT)
        override val restoreCredentials: BridgeS3Credentials? get() = null

        override fun signIn(
            host: BridgeHost,
            account: String?,
        ) {
            dropbox.signIn(host, account)
        }
    }
}

/** The Dropbox account of the person a test invites to a library on Dropbox. */
internal const val INVITED_ACCOUNT = "second.person@example.com"

/**
 * The server a test's Dropbox sign-ins get their tokens from. The folder they sign in to is in memory, where every host
 * built over the same diagnostics reaches it.
 */
class TestDropbox : AutoCloseable {
    private val tokens = TestCatalogs(listOf("" to CatalogAnswer.json(TOKENS)))

    /** Signs [host] in as the folder's owner, or as [account], and returns the folder. */
    fun signIn(
        host: BridgeHost,
        account: String? = null,
    ): BridgeStorageLocation = host.useTestDropbox(tokens.origin, account)

    override fun close() = tokens.close()

    private companion object {
        const val TOKENS =
            """{"access_token":"access","refresh_token":"refresh","token_type":"Bearer","expires_in":3600}"""
    }
}

/**
 * Create the run's library on [host], whose storage is [dropbox]'s folder, and return its id. The library is closed
 * again, so its first open is the caller's.
 */
internal suspend fun createRunLibraryOnDropbox(
    host: BridgeHost,
    dropbox: TestDropbox,
): String {
    val folder = dropbox.signIn(host)
    host.createLibrary(null, "UI Test", "UI Test Phone", BridgeLibrarySetup(host)).use { library ->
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
