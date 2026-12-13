package fm.bae.app.data

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import uniffi.bae_bridge.BridgeConfig
import uniffi.bae_bridge.BridgeRecordedStorage
import uniffi.bae_bridge_shared.BridgeFolderLabel
import uniffi.bae_bridge_shared.BridgeStorageLocation

/**
 * Library configuration mirror, one flow for each live read the settings screens run: the preferences
 * ([config]) and the recorded storage ([recordedStorage]). Each value stream is the only writer of its flow.
 */
class ConfigStore(
    initialConfig: BridgeConfig,
    initialRecordedStorage: BridgeRecordedStorage,
) {
    private val _config = MutableStateFlow(initialConfig)
    val config: StateFlow<BridgeConfig> = _config.asStateFlow()

    private val _recordedStorage = MutableStateFlow(initialRecordedStorage)
    val recordedStorage: StateFlow<BridgeRecordedStorage> = _recordedStorage.asStateFlow()

    fun setConfig(config: BridgeConfig) {
        _config.value = config
    }

    fun setRecordedStorage(recordedStorage: BridgeRecordedStorage) {
        _recordedStorage.value = recordedStorage
    }
}

/** The recorded name and address of the folder the library can open in a browser. */
val BridgeStorageLocation.browserFolder: BridgeFolderLabel?
    get() =
        when (this) {
            is BridgeStorageLocation.Dropbox -> folderLabel
            is BridgeStorageLocation.OneDrive -> folderLabel
            is BridgeStorageLocation.CloudKit, is BridgeStorageLocation.S3 -> null
        }
