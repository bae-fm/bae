package fm.bae.app.ui.settings

import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.RunningDeletion
import fm.bae.app.formatFileSize
import fm.bae.app.requireDisplayableByteCount
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidCard
import fm.bae.app.ui.components.AndroidNote
import fm.bae.app.ui.components.AndroidProgressRing
import fm.bae.app.ui.components.AndroidRadio
import fm.bae.app.ui.components.AndroidRow
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSection
import fm.bae.app.ui.components.AndroidStorageUsage
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.LoadingRing
import fm.bae.app.ui.components.RingShare
import fm.bae.app.ui.components.RowSwitch
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.components.storageUsageSegments
import fm.bae.app.ui.work.countsLayout
import fm.bae.fastvalues.LatestSource
import uniffi.bae_bridge_settings.BridgeCacheLimit
import uniffi.bae_bridge_settings.BridgeCacheLimitChoice
import uniffi.bae_bridge_settings.BridgeDeviceStorage
import uniffi.bae_bridge_settings.BridgeStorageKind

/** The Storage page over what the phone keeps, and the changes it asks for. */
@Composable
fun AndroidSettingsStorage(
    storage: BridgeDeviceStorage,
    asksBeforeUnpinning: Boolean,
    onBack: () -> Unit,
    onClearCache: () -> Unit,
    onKeepUpTo: () -> Unit,
    onOpenReleases: () -> Unit,
    onAskBeforeUnpinning: (Boolean) -> Unit,
    modifier: Modifier = Modifier,
    deleting: () -> RunningDeletion? = { null },
    onDeleteBeforeReset: () -> Unit,
) {
    val format = rememberByteFormat()
    val resources = LocalResources.current
    AndroidScreen(
        title = stringResource(R.string.settings_storage),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidSettingsStorage"),
    ) {
        Column(
            modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(ThemeSpace.edge),
            verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        ) {
            AndroidCard {
                AndroidStorageUsage(
                    total = format(storage.total),
                    of = stringResource(R.string.storage_on_this_phone),
                    segments = storageUsageSegments(storage, { resources.getString(it.label) }, format),
                )
            }
            CacheSection(storage, format, onClearCache, onKeepUpTo)
            PinnedSection(asksBeforeUnpinning, onOpenReleases, onAskBeforeUnpinning)
            BeforeReset(storage.beforeReset, deleting, format, onDeleteBeforeReset)
        }
    }
}

/** Clear cache and Keep up to, under what the cache holds. */
@Composable
private fun CacheSection(
    storage: BridgeDeviceStorage,
    format: (ULong) -> String,
    onClearCache: () -> Unit,
    onKeepUpTo: () -> Unit,
) {
    AndroidSection(stringResource(R.string.storage_kind_cache))
    AndroidCard {
        AndroidRow(
            title = stringResource(R.string.storage_clear_cache),
            subtitle = format(storage.cache),
            action = true,
            enabled = storage.canClearCache,
            onClick = onClearCache,
        )
        AndroidRow(
            title = stringResource(R.string.storage_keep_up_to),
            subtitle = format(storage.cacheLimit.bytes),
            onClick = onKeepUpTo,
        )
    }
    AndroidNote(stringResource(R.string.storage_cache_note))
}

/** The Releases row, which opens the list of releases, and the switch that decides whether Unpin asks first. */
@Composable
private fun PinnedSection(
    asksBeforeUnpinning: Boolean,
    onOpenReleases: () -> Unit,
    onAskBeforeUnpinning: (Boolean) -> Unit,
) {
    AndroidSection(stringResource(R.string.storage_kind_pinned))
    AndroidCard {
        AndroidRow(title = stringResource(R.string.storage_releases), onClick = onOpenReleases)
        val askTitle = stringResource(R.string.storage_ask_before_unpinning)
        AndroidRow(
            title = askTitle,
            subtitle = stringResource(R.string.storage_ask_before_unpinning_note),
            switch = RowSwitch(asksBeforeUnpinning, onAskBeforeUnpinning),
        )
    }
    AndroidNote(stringResource(R.string.storage_pinned_note))
}

/**
 * The data a reset left, while the measurement holds it ([kept]) or its deletion runs, which keeps the row with the
 * size it was confirmed for. It reads [deleting] here, so a deletion starting or ending recomposes this alone.
 */
@Composable
private fun BeforeReset(
    kept: ULong?,
    deleting: () -> RunningDeletion?,
    format: (ULong) -> String,
    onDelete: () -> Unit,
) {
    val running = deleting()
    (running?.size ?: kept)?.let { BeforeResetSection(format(it), running?.share, onDelete) }
}

/** Deleting the [size] a reset kept, with a ring of the [deletionShare] while it runs, when the row is off. */
@Composable
private fun BeforeResetSection(
    size: String,
    deletionShare: LatestSource<Double>?,
    onDelete: () -> Unit,
) {
    AndroidSection(stringResource(R.string.storage_kind_before_reset))
    AndroidCard {
        AndroidRow(
            title = stringResource(R.string.storage_delete_before_reset),
            subtitle = stringResource(R.string.storage_before_reset_nothing_uses, size),
            action = true,
            destructive = true,
            enabled = deletionShare == null,
            trailing =
                deletionShare?.let {
                    { LoadingRing { AndroidProgressRing(RingShare.Followed(it, turnsWithoutShare = true)) } }
                },
            onClick = onDelete,
        )
    }
}

/** The name of a kind of what the phone keeps. */
private val BridgeStorageKind.label: Int
    @StringRes
    get() =
        when (this) {
            BridgeStorageKind.PINNED -> R.string.storage_kind_pinned
            BridgeStorageKind.CACHE -> R.string.storage_kind_cache
            BridgeStorageKind.LIBRARY -> R.string.storage_kind_library
            BridgeStorageKind.BEFORE_RESET -> R.string.storage_kind_before_reset
        }

/** A byte count as the phone writes sizes, "1.2 GB". */
@Composable
internal fun rememberByteFormat(): (ULong) -> String {
    val context = LocalContext.current
    return remember(context) { { bytes -> context.formatFileSize(bytes.requireDisplayableByteCount()) } }
}

/** How much audio the cache keeps: a radio row for each of [limits], [selected] checked. */
@Composable
fun keepUpToParts(
    limits: List<BridgeCacheLimit>,
    selected: BridgeCacheLimitChoice,
    onSelect: (BridgeCacheLimitChoice) -> Unit,
    onDismiss: () -> Unit,
): DialogParts {
    val format = rememberByteFormat()
    return DialogParts(
        title = stringResource(R.string.storage_keep_up_to),
        content = {
            Column(modifier = Modifier.selectableGroup()) {
                for (limit in limits) {
                    AndroidRadio(
                        label = format(limit.bytes),
                        checked = limit.choice == selected,
                        onClick = { onSelect(limit.choice) },
                    )
                }
            }
        },
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
}

/** The question before deleting the [bytes] the reset kept. */
@Composable
fun deleteBeforeResetParts(
    bytes: ULong,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.storage_delete_before_reset_title),
        message = stringResource(R.string.storage_delete_before_reset_body, rememberByteFormat()(bytes)),
        action = DialogAction(stringResource(R.string.storage_delete), onConfirm, destructive = true),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
