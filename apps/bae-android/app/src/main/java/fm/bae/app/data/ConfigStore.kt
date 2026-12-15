package fm.bae.app.data

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import uniffi.bae_bridge_settings.BridgeConfig
import uniffi.bae_bridge_settings.BridgeRecordedStorage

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
