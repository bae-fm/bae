package fm.bae.app.ui.albumpage

import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LibraryHome
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidMenuAction
import fm.bae.app.ui.components.AndroidMenuDivider
import fm.bae.app.ui.components.AndroidMenuHeading
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.work.countsLayout

/** The menu's Pin or Unpin item for the release in view. */
class PinMenuItem(
    val pinned: Boolean,
    val onClick: () -> Unit,
)

/** The menu's first group: what plays the release or queues it. */
class PlayMenuActions(
    val onShuffle: () -> Unit,
    val onPlayNext: () -> Unit,
    val onAddToQueue: () -> Unit,
)

sealed interface AlbumRatingAction {
    class Rate(
        val onClick: () -> Unit,
    ) : AlbumRatingAction

    class Heart(
        val hearters: String?,
        val hearted: Boolean,
        val onChoose: (Boolean) -> Unit,
    ) : AlbumRatingAction
}

/**
 * What the album's menu does. [play] is absent when the release cannot play on this device.
 * [pin] answers `null` while the page's own control is the way to act on the
 * release's pin, and is read only while the menu draws its items, so a change of the pin's offer does not run the
 * menu's owner. [onSetPrimaryRelease] is `null` when the release in view already is the album's
 * primary one or the album holds one release.
 */
class AlbumMenuActions(
    val play: PlayMenuActions?,
    val rating: @Composable () -> AlbumRatingAction?,
    val pin: @Composable () -> PinMenuItem?,
    val onSetPrimaryRelease: (() -> Unit)?,
    val onDelete: () -> Unit,
)

/**
 * The album's options, the ⋮ at the end of the page's bar. The middle group offers Rate under Stars,
 * Add heart or Remove heart under Heart, and no rating action under None. It also holds the pin
 * and primary release actions when they apply.
 */
@Composable
fun AndroidAlbumMenu(
    actions: AlbumMenuActions,
    modifier: Modifier = Modifier,
) {
    val expanded = remember { mutableStateOf(false) }
    Box(modifier = modifier.countsLayout("AndroidAlbumMenu")) {
        AndroidIconButton(SymbolIcons.MoreVert, stringResource(R.string.album_options), onClick = {
            expanded.value =
                true
        })
        AndroidMenu(expanded = expanded, onDismissRequest = { expanded.value = false }) {
            AlbumMenuItems(actions, close = { expanded.value = false })
        }
    }
}

/** The menu contents, also drawn by the shots that show an open menu. */
@Composable
fun AlbumMenuItems(
    actions: AlbumMenuActions,
    close: () -> Unit,
) {
    actions.play?.let { play ->
        AndroidMenuAction(stringResource(R.string.shuffle), close, play.onShuffle)
        AndroidMenuAction(stringResource(R.string.play_next), close, play.onPlayNext)
        AndroidMenuAction(stringResource(R.string.add_to_queue), close, play.onAddToQueue)
    }
    val rating = actions.rating()
    val pin = actions.pin()
    val hasMiddleGroup = rating != null || pin != null || actions.onSetPrimaryRelease != null
    if (actions.play != null && hasMiddleGroup) AndroidMenuDivider()
    RatingMenuItems(rating, close)
    pin?.let {
        AndroidMenuAction(stringResource(if (it.pinned) R.string.unpin else R.string.pin), close, it.onClick)
    }
    actions.onSetPrimaryRelease?.let {
        AndroidMenuAction(stringResource(R.string.set_primary_release), close, it)
    }
    if (actions.play != null || hasMiddleGroup) AndroidMenuDivider()
    AndroidMenuAction(stringResource(R.string.delete_album), close, actions.onDelete)
}

@Composable
private fun RatingMenuItems(
    rating: AlbumRatingAction?,
    close: () -> Unit,
) {
    when (rating) {
        null -> {
            Unit
        }

        is AlbumRatingAction.Rate -> {
            AndroidMenuAction(stringResource(R.string.rate), close, rating.onClick)
        }

        is AlbumRatingAction.Heart -> {
            rating.hearters?.let { AndroidMenuHeading(it) }
            val label = if (rating.hearted) R.string.album_remove_heart else R.string.album_add_heart
            AndroidMenuAction(stringResource(label), close) { rating.onChoose(!rating.hearted) }
        }
    }
}

/**
 * Asks before an album of the library at [home] is deleted: what goes with it, what stays, and that it can't be
 * undone.
 */
@Composable
fun AndroidAlbumDelete(
    home: LibraryHome,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
) {
    AndroidDialog(
        onDismissRequest = onDismiss,
        parts = deleteAlbumParts(home, onConfirm, onDismiss),
        modifier = Modifier.countsLayout("AndroidAlbumDelete"),
    )
}

/** What the album's delete confirmation says and offers. */
@Composable
fun deleteAlbumParts(
    home: LibraryHome,
    onConfirm: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        width = WIDE_DIALOG_WIDTH,
        title = stringResource(R.string.delete_album_confirm_title),
        message =
            stringResource(
                when (home) {
                    LibraryHome.Cloud -> R.string.delete_album_confirm_body
                    is LibraryHome.Computer -> R.string.delete_album_confirm_body_on_computer
                },
            ),
        action = DialogAction(stringResource(R.string.delete_album_confirm), onConfirm, destructive = true),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
    )
