package fm.bae.app.ui.settings

import android.content.Context
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.RestorePlaybackPref
import fm.bae.app.data.LiveValue
import fm.bae.app.data.SyncLine
import fm.bae.app.factSeparator
import fm.bae.app.formatFileSize
import fm.bae.app.requireDisplayableByteCount
import fm.bae.app.ui.appearance.LocalAppearanceStore
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.navigation.LibraryDestination
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_settings.BridgeConfig
import uniffi.bae_bridge_settings.BridgeDeviceStorage

/** The sections Settings opens as a page of its own. */
enum class SettingsPage {
    Appearance,
    Playback,
    About,
}

/** What each Settings row says under its title: where that setting stands. */
data class SettingsSummaries(
    val appearance: String,
    /** The library's name and sync state; whichever has been read so far, none before either has. */
    val library: String?,
    val playback: String,
    val transfers: String,
    /** The total this phone keeps for the library; none before core has measured it. */
    val storage: String?,
    val about: String,
)

/**
 * Settings as rows on a card, in the order of the Mac's sidebar, each opening a
 * page: those of [SettingsPage] through [onOpen], Library, Transfers and Storage,
 * which are screens of their own, through [onPush]. Each row reads its own line of [summaries], so a line that
 * changes runs its row and no other.
 */
@Composable
internal fun SettingsMenu(
    summaries: State<SettingsSummaries>,
    onOpen: (SettingsPage) -> Unit,
    onPush: (LibraryDestination) -> Unit,
) {
    Column(modifier = Modifier.padding(ThemeSpace.edge).countsLayout("SettingsMenu")) {
        AndroidCard {
            SummaryRow(
                title = stringResource(R.string.appearance_title),
                summaries = summaries,
                line = SettingsSummaries::appearance,
                onClick = { onOpen(SettingsPage.Appearance) },
            )
            SummaryRow(
                title = stringResource(R.string.settings_library),
                summaries = summaries,
                line = SettingsSummaries::library,
                onClick = { onPush(LibraryDestination.Library) },
            )
            SummaryRow(
                title = stringResource(R.string.settings_playback),
                summaries = summaries,
                line = SettingsSummaries::playback,
                onClick = { onOpen(SettingsPage.Playback) },
            )
            SummaryRow(
                title = stringResource(R.string.settings_transfers),
                summaries = summaries,
                line = SettingsSummaries::transfers,
                onClick = { onPush(LibraryDestination.Transfers) },
            )
            SummaryRow(
                title = stringResource(R.string.settings_storage),
                summaries = summaries,
                line = SettingsSummaries::storage,
                onClick = { onPush(LibraryDestination.Storage) },
            )
            SummaryRow(
                title = stringResource(R.string.settings_about),
                summaries = summaries,
                line = SettingsSummaries::about,
                onClick = { onOpen(SettingsPage.About) },
            )
        }
    }
}

/** A Settings row under [title] whose line is [line] of [summaries]; it runs again only when that line changes. */
@Composable
private fun SummaryRow(
    title: String,
    summaries: State<SettingsSummaries>,
    line: (SettingsSummaries) -> String?,
    onClick: () -> Unit,
) {
    val subtitle by remember(summaries, line) { derivedStateOf { line(summaries.value) } }
    AndroidRow(title = title, subtitle = subtitle, onClick = onClick, modifier = Modifier.countsLayout("SummaryRow"))
}

/**
 * The summaries of a Settings menu, from what its reads show now: this device's [config], the library's name,
 * the [line] of the sync status and what core measured of the phone's storage. The state reads them when a row asks
 * for its line, so no composable that passes it on runs when one of them changes. The playback summary reads this
 * device's restore-on-launch choice as the menu comes up, which is each time a page closes.
 */
@Composable
internal fun rememberSettingsSummaries(
    config: State<BridgeConfig>,
    libraryName: SettingsRead<String>,
    line: State<SyncLine>,
    deviceStorage: DeviceStorageModel,
): State<SettingsSummaries> {
    val context = LocalContext.current
    val resources = LocalResources.current
    val appearance = LocalAppearanceStore.current.preferences.collectAsState()
    val restoresOnLaunch = remember(context) { RestorePlaybackPref.load(context) }
    val version = installedVersion()
    return remember(
        context,
        resources,
        config,
        libraryName,
        line,
        deviceStorage,
        appearance,
        restoresOnLaunch,
        version,
    ) {
        derivedStateOf {
            val separator = context.factSeparator()
            val appearanceWords =
                listOf(appearance.value.mode.label, appearance.value.tone.label, appearance.value.accent.label)
            val playbackWords =
                listOfNotNull(
                    R.string.settings_summary_pauses_between_sides.takeIf { config.value.pauseBetweenSides },
                    R.string.settings_summary_restores_on_launch.takeIf { restoresOnLaunch },
                )
            val pins = config.value.maxConcurrentDownloads.toInt()
            SettingsSummaries(
                appearance = appearanceWords.joinToString(separator) { resources.getString(it) },
                library =
                    listOfNotNull(libraryName.value, syncLineText(context, line.value))
                        .joinToString(separator)
                        .ifEmpty { null },
                playback =
                    if (playbackWords.isEmpty()) {
                        resources.getString(R.string.settings_summary_off)
                    } else {
                        playbackWords.joinToString(separator) { resources.getString(it) }
                    },
                transfers = resources.getQuantityString(R.plurals.transfers_pins_summary, pins, pins),
                storage = storageSummary(deviceStorage.read, context),
                about = resources.getString(R.string.settings_about_summary, version),
            )
        }
    }
}

/**
 * The Storage row's line: the total this phone keeps, "3.9 GB on this phone". None before core has measured it, and
 * none while its last read failed: no total is known then.
 */
fun storageSummary(
    deviceStorage: LiveValue<BridgeDeviceStorage>?,
    context: Context,
): String? =
    (deviceStorage as? LiveValue.Current)?.let { current ->
        val total = context.formatFileSize(current.value.total.requireDisplayableByteCount())
        context.getString(R.string.settings_storage_summary, total)
    }

/** The version of bae installed, read from the package rather than BuildConfig so it reflects what is installed. */
@Composable
internal fun installedVersion(): String {
    val context = LocalContext.current
    return remember(context) {
        checkNotNull(context.packageManager.getPackageInfo(context.packageName, 0).versionName) {
            "the app manifest always carries versionName"
        }
    }
}
