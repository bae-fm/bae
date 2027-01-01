package fm.bae.app.data

import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import uniffi.bae_bridge_shared.BridgeStorageLocation

/**
 * Where the library is kept, as the words about its files name the place: the cloud, or one of the person's computers.
 */
sealed interface LibraryHome {
    /** At a storage provider, or nowhere yet, for a library that does not sync. */
    data object Cloud : LibraryHome

    /** On the computer with this [name]. */
    data class Computer(
        val name: String,
    ) : LibraryHome

    companion object {
        /** The home of a library stored at [location], as core records it; null while the library does not sync. */
        fun of(location: BridgeStorageLocation?): LibraryHome =
            when (location) {
                is BridgeStorageLocation.OwnComputer -> {
                    // Core leaves the name out on the keeping computer itself, which no phone is.
                    Computer(checkNotNull(location.computer) { "the computer that keeps the library has no name" })
                }

                is BridgeStorageLocation.S3, is BridgeStorageLocation.Dropbox, is BridgeStorageLocation.OneDrive,
                is BridgeStorageLocation.CloudKit, null,
                -> {
                    Cloud
                }
            }
    }
}

/** The home of the library this config is of, as its recorded storage says it at this call. */
val ConfigStore.homeNow: LibraryHome get() = LibraryHome.of(recordedStorage.value.location)

/** [homeNow], which runs its reader again when it changes. */
@Composable
fun ConfigStore.libraryHome(): LibraryHome {
    val recorded by recordedStorage.collectAsState()
    return LibraryHome.of(recorded.location)
}
