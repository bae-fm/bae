package fm.bae.app.shots

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import fm.bae.app.BugReports
import fm.bae.app.LocalBugReports
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.settings.AndroidSettingsAbout
import fm.bae.app.ui.settings.AndroidSettingsAppearance
import fm.bae.app.ui.settings.AndroidSettingsList
import fm.bae.app.ui.settings.AndroidSettingsPlayback
import fm.bae.app.ui.settings.AndroidSettingsTransfers
import fm.bae.app.ui.settings.LoudnessChoices
import fm.bae.app.ui.settings.SettingsSummaries
import org.junit.Test
import uniffi.bae_bridge_settings.BridgeLoudness
import uniffi.bae_bridge_shared.BridgeCastTranscodeFormat
import uniffi.bae_bridge_shared.BridgeSidePauseCountdown

/** The shots of the ready android.settings.* boards for the Settings list and the pages it opens. */
class SettingsPageShots : BaeBoardShot() {
    /** The Settings list over a library that synced. */
    @Test
    fun androidSettingsList() =
        shot("android.settings.list") {
            ScreenScene { AndroidSettingsList(mutableStateOf(summaries("Home music · Synced")), {}, {}, onPush = {}) }
        }

    /** The Settings list over a library whose phone is offline. */
    @Test
    fun androidSettingsListLibraryOffline() =
        shot("android.settings.list.library-offline") {
            ScreenScene { AndroidSettingsList(mutableStateOf(summaries("Home music · Offline")), {}, {}, onPush = {}) }
        }

    /** The Settings list over a library whose cloud is full. */
    @Test
    fun androidSettingsListSyncProblem() =
        shot("android.settings.list.sync-problem") {
            ScreenScene { AndroidSettingsList(mutableStateOf(summaries("Home music · Cloud full")), {}, {}, onPush = {}) }
        }

    /** The About page: the sheep over the version. */
    @Test
    fun androidSettingsAbout() = shot("android.settings.about") { ScreenScene { AndroidSettingsAbout(version = "0.0-dev", onBack = {}) } }

    /** The Appearance page on a phone that follows the system, in Midnight and Pink. */
    @Test
    fun androidSettingsAppearance() =
        shot("android.settings.appearance") {
            CompositionLocalProvider(LocalBugReports provides BugReports()) {
                ScreenScene(SYSTEM_APPEARANCE) { AndroidSettingsAppearance(onBack = {}) }
            }
        }

    /** The Playback page with pausing between sides on, never resuming by itself, restoring on launch, no Play on. */
    @Test
    fun androidSettingsPlayback() =
        shot("android.settings.playback") {
            ScreenScene {
                AndroidSettingsPlayback(
                    pauseBetweenSides = true,
                    countdown = BridgeSidePauseCountdown.OFF,
                    loudness = BridgeLoudness.ALBUM,
                    restoreOnLaunch = true,
                    playOnEnabled = false,
                    receivers = { emptyList() },
                    listsNothing = { true },
                    connecting = { null },
                    transcodeFormat = BridgeCastTranscodeFormat.MP3,
                    onBack = {},
                    onPauseBetweenSides = {},
                    onCountdown = {},
                    onLoudness = {},
                    onRestoreOnLaunch = {},
                    onPlayOnEnabledChange = {},
                    onPlayOn = {},
                    onDisconnect = {},
                    onTranscodeFormatChange = {},
                )
            }
        }

    /** The Playback page's Loudness section with Per album chosen, as the board draws it. */
    @Test
    fun androidSettingsPlaybackLoudness() =
        shot("android.settings.playback.loudness") {
            ScreenScene {
                AndroidScreen(title = "Playback", onBack = {}, modifier = Modifier.fillMaxSize()) {
                    // The section is drawn where the page puts it, under the card above it: the column's 8 dp spacing
                    // and the section's own top padding make the board's 24 dp.
                    Column(
                        modifier =
                            Modifier.fillMaxSize().padding(
                                start = ThemeSpace.edge,
                                top = ThemeSpace.related,
                                end = ThemeSpace.edge,
                                bottom = ThemeSpace.edge,
                            ),
                        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
                    ) {
                        LoudnessChoices(selected = BridgeLoudness.ALBUM, onSelect = {})
                    }
                }
            }
        }

    /** The Transfers page with pins waiting for Wi-Fi off, three pins at once. */
    @Test
    fun androidSettingsTransfers() =
        shot("android.settings.transfers") {
            ScreenScene {
                AndroidSettingsTransfers(
                    unmeteredOnly = LiveValue.Current(false),
                    concurrency = 3u,
                    limit = 8u,
                    onBack = {},
                    onSetUnmeteredOnly = {},
                    onSelectConcurrency = {},
                )
            }
        }
}

private fun summaries(library: String) =
    SettingsSummaries(
        appearance = "System · Midnight · Pink",
        library = library,
        playback = "Pauses between sides · Restores on launch",
        transfers = "3 pins at once",
        storage = "3.9 GB on this phone",
        about = "Version 0.0-dev",
    )
