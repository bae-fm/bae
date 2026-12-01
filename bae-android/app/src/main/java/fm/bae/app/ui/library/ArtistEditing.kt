package fm.bae.app.ui.library

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.ImageBitmap
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.data.DecodeSize
import fm.bae.app.data.decodeBytes
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidDialog
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidMenu
import fm.bae.app.ui.components.AndroidMenuAction
import fm.bae.app.ui.components.AndroidTextField
import fm.bae.app.ui.components.Artwork
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.DialogAction
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.WIDE_DIALOG_WIDTH
import fm.bae.app.ui.components.readPickedImage
import fm.bae.app.ui.rememberScreenScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import uniffi.bae_bridge.BridgeArtistPictureChange
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeMergeCandidate
import uniffi.bae_bridge.BridgePersonHead
import java.io.IOException

private val logger = BaeLogger("bae.ArtistEditing")

/** The side of the edit dialog's picture, which the board draws as a circle. */
private val EDIT_PICTURE_SIZE = 96.dp

/** What the artist page opens over itself, or in its place: nothing, or one step of an edit or a merge. */
internal sealed interface ArtistTask {
    data object None : ArtistTask

    /** The Edit artist dialog. */
    data object Editing : ArtistTask

    /** The screen that finds the other artist of a merge. */
    data object PickingMerge : ArtistTask

    /** The dialog that asks which name the merge of the page's artist and [other] keeps. */
    data class ConfirmingMerge(
        val other: BridgeMergeCandidate,
    ) : ArtistTask
}

/** The ⋮ button of the artist page's bar, which opens the page's menu. */
@Composable
internal fun ArtistOptionsMenu(
    onEdit: () -> Unit,
    onMerge: () -> Unit,
) {
    var expanded by remember { mutableStateOf(false) }
    Box {
        AndroidIconButton(SymbolIcons.MoreVert, stringResource(R.string.artist_options), onClick = { expanded = true })
        AndroidMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            ArtistMenuItems(onEdit = onEdit, onMerge = onMerge, close = { expanded = false })
        }
    }
}

/** The artist page's menu: Edit artist and Merge artist. The shots draw it open. */
@Composable
internal fun ArtistMenuItems(
    onEdit: () -> Unit,
    onMerge: () -> Unit,
    close: () -> Unit,
) {
    AndroidMenuAction(stringResource(R.string.artist_edit), close, onEdit)
    AndroidMenuAction(stringResource(R.string.artist_merge), close, onMerge)
}

/** What the edit dialog does to the artist's picture once the person saves. */
internal sealed interface PictureChoice {
    /** The picture stays as the artist has it. */
    data object Kept : PictureChoice

    /** The picture becomes the image the person picked: its [bytes], which the dialog shows as [bitmap]. */
    class Picked(
        val bytes: ByteArray,
        val bitmap: ImageBitmap,
    ) : PictureChoice

    /** The artist has no picture. */
    data object Removed : PictureChoice
}

/**
 * The Edit artist dialog for [artist]: its picture, which the person changes from the system's photo picker or
 * removes, and its name. Save hands both to [onSave] and closes the dialog; Cancel closes it.
 */
@Composable
internal fun ArtistEditDialog(
    artist: BridgePersonHead,
    onSave: (String, BridgeArtistPictureChange) -> Unit,
    onDismiss: () -> Unit,
    onUnreadablePicture: (DisplayError) -> Unit,
) {
    var name by remember(artist.artistId) { mutableStateOf(artist.name) }
    var picture by remember(artist.artistId) { mutableStateOf<PictureChoice>(PictureChoice.Kept) }
    val scope = rememberScreenScope()
    val context = LocalContext.current
    val picturePixels = with(LocalDensity.current) { EDIT_PICTURE_SIZE.roundToPx() }
    val unreadable = stringResource(R.string.people_picture_unreadable)
    val picker =
        rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
            if (uri == null) return@rememberLauncherForActivityResult
            scope.launch {
                // A picked file that cannot be read or decoded is the person's to hear of, not a bug.
                try {
                    val bytes = readPickedImage(context, uri)
                    val bitmap =
                        withContext(Dispatchers.Default) { decodeBytes(bytes, DecodeSize.FitTo(picturePixels)) }
                            ?: throw IOException("the picked file holds no image Android decodes")
                    picture = PictureChoice.Picked(bytes, bitmap.asImageBitmap())
                } catch (e: IOException) {
                    logger.error("could not read the picked picture", e)
                    onUnreadablePicture(DisplayError(line = unreadable, detail = e.message))
                }
            }
        }
    AndroidDialog(
        onDismissRequest = onDismiss,
        artistEditParts(
            name = name,
            onNameChange = { name = it },
            picture = picture,
            current = artist.picture,
            onChangePicture = {
                picker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly))
            },
            onRemovePicture = { picture = PictureChoice.Removed },
            onSave = {
                onDismiss()
                onSave(name, picture.change)
            },
            onDismiss = onDismiss,
        ),
    )
}

/** What the edit dialog says and offers; the shots draw it in place. */
@Composable
internal fun artistEditParts(
    name: String,
    onNameChange: (String) -> Unit,
    picture: PictureChoice,
    current: BridgeImageRef?,
    onChangePicture: () -> Unit,
    onRemovePicture: () -> Unit,
    onSave: () -> Unit,
    onDismiss: () -> Unit,
): DialogParts =
    DialogParts(
        title = stringResource(R.string.artist_edit_title),
        width = WIDE_DIALOG_WIDTH,
        action = DialogAction(stringResource(R.string.save), onSave, enabled = name.isNotBlank()),
        dismiss = DialogAction(stringResource(R.string.cancel), onDismiss),
        content = {
            Column {
                Column(
                    modifier = Modifier.fillMaxWidth().padding(top = 4.dp, bottom = ThemeSpace.edge),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
                ) {
                    EditedPicture(picture, current)
                    Row(horizontalArrangement = Arrangement.spacedBy(4.dp)) {
                        AndroidButton(onClick = onChangePicture, kind = ButtonKind.TEXT) {
                            Text(stringResource(R.string.artist_change_picture))
                        }
                        if (picture.shows(current)) {
                            AndroidButton(onClick = onRemovePicture, kind = ButtonKind.TEXT) {
                                Text(stringResource(R.string.people_picture_remove))
                            }
                        }
                    }
                }
                AndroidTextField(
                    value = name,
                    onValueChange = onNameChange,
                    label = stringResource(R.string.artist_name),
                    modifier = Modifier.fillMaxWidth(),
                )
            }
        },
    )

/** The picture the dialog shows: the one the person picked, else the artist's own, else the missing picture. */
@Composable
private fun EditedPicture(
    picture: PictureChoice,
    current: BridgeImageRef?,
) {
    val modifier = Modifier.size(EDIT_PICTURE_SIZE)
    if (picture is PictureChoice.Picked) {
        Image(
            bitmap = picture.bitmap,
            contentDescription = null,
            contentScale = ContentScale.Crop,
            modifier = modifier.clip(CircleShape),
        )
    } else {
        val shown = if (picture == PictureChoice.Kept) current else null
        Artwork(
            cover = shown,
            cornerRadius = EDIT_PICTURE_SIZE / 2,
            iconPadding = ThemeSpace.section,
            modifier = modifier,
        )
    }
}

/** Whether the dialog shows a picture, which Remove picture then takes away. */
private fun PictureChoice.shows(current: BridgeImageRef?): Boolean =
    when (this) {
        is PictureChoice.Picked -> true
        PictureChoice.Kept -> current != null
        PictureChoice.Removed -> false
    }

/** The change a save makes to the artist's picture. */
private val PictureChoice.change: BridgeArtistPictureChange
    get() =
        when (this) {
            is PictureChoice.Picked -> BridgeArtistPictureChange.Replace(bytes)
            PictureChoice.Kept -> BridgeArtistPictureChange.Keep
            PictureChoice.Removed -> BridgeArtistPictureChange.Remove
        }
