package fm.bae.app.ui.settings

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.Logo
import fm.bae.app.ui.navigation.LibraryDestination
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.Dispatchers
import uniffi.bae_bridge.BridgeScreen
import uniffi.bae_bridge.BridgeTelemetryEvent

/** Per-device settings, reached from the gear in the library top bar. */
@Composable
internal fun SettingsScreen(
    session: OpenLibrary,
    onBack: () -> Unit,
    onPush: (LibraryDestination) -> Unit,
    modifier: Modifier = Modifier,
    ioDispatcher: CoroutineDispatcher = Dispatchers.IO,
) {
    val config by session.configStore.config.collectAsState()

    LaunchedEffect(session) {
        session.diagnostics.event(BridgeTelemetryEvent.ScreenOpened(BridgeScreen.SETTINGS))
    }

    var page by rememberSaveable { mutableStateOf<SettingsPage?>(null) }
    BackHandler(enabled = page != null) { page = null }

    when (page) {
        null -> {
            val libraryName = rememberLibraryNameRead(session)
            val line by session.syncStatusStore.line.collectAsState()
            val sync = syncRowSummary(line)
            val deviceStorage = rememberDeviceStorageModel(session)
            AndroidSettingsList(
                summaries = rememberSettingsSummaries(config, libraryName.value, sync, deviceStorage.read),
                onBack = onBack,
                onOpen = { page = it },
                onPush = onPush,
                modifier = modifier.countsLayout("SettingsScreen"),
            )
        }

        SettingsPage.Appearance -> {
            AndroidSettingsAppearance(onBack = { page = null }, modifier = modifier.countsLayout("SettingsScreen"))
        }

        SettingsPage.Playback -> {
            SettingsPlaybackSection(
                session = session,
                config = config,
                ioDispatcher = ioDispatcher,
                onBack = { page = null },
                modifier = modifier.countsLayout("SettingsScreen"),
            )
        }

        SettingsPage.About -> {
            AndroidSettingsAbout(
                version = installedVersion(),
                onBack = { page = null },
                modifier = modifier.countsLayout("SettingsScreen"),
            )
        }
    }
}

/** The Settings list: a row for each page. */
@Composable
internal fun AndroidSettingsList(
    summaries: SettingsSummaries,
    onBack: () -> Unit,
    onOpen: (SettingsPage) -> Unit,
    modifier: Modifier = Modifier,
    onPush: (LibraryDestination) -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.settings),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidSettingsList"),
    ) {
        Column(modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
            SettingsMenu(summaries = summaries, onOpen = onOpen, onPush = onPush)
        }
    }
}

/** The About page: the sheep over the installed [version]. */
@Composable
internal fun AndroidSettingsAbout(
    version: String,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.settings_about),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidSettingsAbout"),
    ) {
        Column(modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
            SettingsAboutSection(version)
        }
    }
}

/** The Appearance page: theme, tone and accent. */
@Composable
internal fun AndroidSettingsAppearance(
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.appearance_title),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidSettingsAppearance"),
    ) {
        Column(modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
            AppearanceSection()
        }
    }
}

@Composable
internal fun SettingsAboutSection(version: String) {
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(horizontal = ThemeSpace.edge)
                .countsLayout("SettingsAboutSection"),
    ) {
        Box(
            modifier = Modifier.fillMaxWidth().padding(top = ThemeSpace.page, bottom = ThemeSpace.section),
            contentAlignment = Alignment.Center,
        ) {
            Logo(size = ABOUT_LOGO_SIZE, bob = true, glow = false)
        }
        AndroidCard {
            AndroidRow(title = stringResource(R.string.settings_version), subtitle = version)
        }
    }
}

private val ABOUT_LOGO_SIZE = 96.dp
