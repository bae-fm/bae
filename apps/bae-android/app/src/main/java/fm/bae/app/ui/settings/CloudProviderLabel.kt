package fm.bae.app.ui.settings

import android.content.Context
import androidx.annotation.StringRes
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeStorageLocation

/** The provider's name as the person knows it. */
@Composable
fun cloudProviderLabel(provider: BridgeCloudProvider): String = stringResource(cloudProviderName(provider))

/** The string resource of the provider's name, for code that reads resources through a context. */
@StringRes
internal fun cloudProviderName(provider: BridgeCloudProvider): Int =
    when (provider) {
        BridgeCloudProvider.S3 -> R.string.cloud_provider_s3
        BridgeCloudProvider.CLOUD_KIT -> R.string.cloud_provider_icloud
        BridgeCloudProvider.DROPBOX -> R.string.cloud_provider_dropbox
        BridgeCloudProvider.ONE_DRIVE -> R.string.cloud_provider_onedrive
        BridgeCloudProvider.OWN_COMPUTER -> R.string.core_cloud_own_computer
        BridgeCloudProvider.STORAGE_SERVICE -> R.string.cloud_provider_bae_cloud
    }

/**
 * The provider with the account or bucket a library is in, as restore and
 * library rows show it: "Dropbox · ana@example.com", "S3-compatible · bucket
 * (endpoint)", "iCloud". The endpoint is the one the person entered; Amazon S3
 * has none, so its region names the place instead. A Dropbox or OneDrive
 * location coven hasn't set up has no account yet. A library that a computer
 * keeps shows the computer's name, where this device knows it.
 */
fun Context.storageLocationLabel(location: BridgeStorageLocation): String {
    val provider = getString(cloudProviderName(storageProvider(location)))
    return when (location) {
        is BridgeStorageLocation.S3 -> {
            val place = location.endpoint ?: location.region
            getString(R.string.storage_location_bucket, provider, location.bucket, place)
        }

        is BridgeStorageLocation.Dropbox -> {
            location.accountLabel?.let { getString(R.string.storage_location_account, provider, it) } ?: provider
        }

        is BridgeStorageLocation.OneDrive -> {
            location.accountLabel?.let { getString(R.string.storage_location_account, provider, it) } ?: provider
        }

        is BridgeStorageLocation.CloudKit, is BridgeStorageLocation.StorageService -> {
            provider
        }

        is BridgeStorageLocation.OwnComputer -> {
            location.computer ?: provider
        }
    }
}

/** [Context.storageLocationLabel] for a screen. */
@Composable
fun storageLocationLabel(location: BridgeStorageLocation): String = LocalContext.current.storageLocationLabel(location)
