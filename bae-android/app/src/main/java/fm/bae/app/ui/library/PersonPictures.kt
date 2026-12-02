package fm.bae.app.ui.library

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.readPickedImage
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.settings.ReadFailure
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgePersonPicture
import java.io.IOException

private val logger = BaeLogger("bae.PersonPictures")

/** The side of a picture's tile on the pictures screen. */
private val PICTURE_TILE = 116.dp

/**
 * The action that adds a picture to [artistId]: it opens the system's photo picker and keeps the picked image, the
 * person's first picture becoming their main one. A file that cannot be read is the person's to hear of.
 */
@Composable
internal fun rememberPictureAdder(
    session: OpenLibrary,
    artistId: String,
): () -> Unit {
    val scope = rememberScreenScope()
    val context = LocalContext.current
    val unreadable = stringResource(R.string.people_picture_unreadable)
    val picker =
        rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
            if (uri == null) return@rememberLauncherForActivityResult
            scope.launch {
                try {
                    val bytes = readPickedImage(context, uri)
                    session.messages.perform("keep a picture of $artistId") {
                        session.appHandle.keepPersonPicture(artistId, bytes, null)
                    }
                } catch (e: IOException) {
                    logger.error("could not read the picked picture", e)
                    session.messages.show(DisplayError(line = unreadable, detail = e.message))
                }
            }
        }
    return { picker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }
}

/**
 * The pictures screen of the person [artistId]: the pictures kept for them, which the person opens to make one the
 * main picture or remove it, and Add picture… in the bar. Close returns to the editor.
 */
@Composable
internal fun PersonPicturesScreen(
    session: OpenLibrary,
    artistId: String,
    onClose: () -> Unit,
) {
    val read = rememberPersonRead(session, artistId, "a person's pictures") { it.personPictures(artistId) }
    val add = rememberPictureAdder(session, artistId)
    var opened by remember(artistId) { mutableStateOf<BridgePersonPicture?>(null) }
    val pictures = read.value?.pictures.orEmpty()
    PersonPicturesPage(
        pictures = pictures,
        failure = read.state as? LiveValue.Failed,
        onRetry = read::watch,
        onClose = onClose,
        onAdd = add,
        onOpen = { opened = it },
    )
    opened?.let { picture ->
        PersonPictureViewer(
            picture = picture,
            onClose = { opened = null },
            onUseAsMain = {
                opened = null
                session.messages.perform("make a picture of $artistId the main one") {
                    session.appHandle.setMainPersonPicture(artistId, picture.pictureId)
                }
            },
            onRemove = {
                opened = null
                session.messages.perform("remove a picture of $artistId") {
                    session.appHandle.removePersonPicture(artistId, picture.pictureId)
                }
            },
        )
    }
}

/** The pictures screen: Close, the title and Add picture… in its bar over the kept pictures, or a read's failure. */
@Composable
internal fun PersonPicturesPage(
    pictures: List<BridgePersonPicture>,
    failure: LiveValue.Failed?,
    onRetry: () -> Unit,
    onClose: () -> Unit,
    onAdd: () -> Unit,
    onOpen: (BridgePersonPicture) -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.person_pictures),
        onBack = onClose,
        backLabel = stringResource(R.string.close),
        closes = true,
        actions = {
            AndroidButton(onClick = onAdd, kind = ButtonKind.TEXT) {
                Text(stringResource(R.string.person_edit_add_picture))
            }
        },
    ) {
        if (failure != null) {
            ReadFailure(error = failure.error, onRetry = onRetry)
        } else {
            KeptPictureGrid(pictures, onOpen)
        }
    }
}

/** The Kept heading over the kept pictures' tiles. */
@Composable
internal fun KeptPictureGrid(
    pictures: List<BridgePersonPicture>,
    onOpen: (BridgePersonPicture) -> Unit,
) {
    Column(
        modifier = Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(vertical = ThemeSpace.edge),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
    ) {
        AndroidSearchSection(title = stringResource(R.string.person_pictures_kept))
        FlowRow(
            modifier = Modifier.padding(horizontal = ThemeSpace.edge),
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
            verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        ) {
            pictures.forEach { picture ->
                PictureTile(
                    picture = picture.image,
                    size = PICTURE_TILE,
                    main = picture.isMain,
                    modifier = Modifier.clickable(role = Role.Button) { onOpen(picture) },
                )
            }
        }
    }
}

/**
 * One kept picture over black, filling the screen's width, with where it is from under it and its actions at the
 * foot: Remove, and Use as main, which the main picture lacks.
 */
@Composable
internal fun PersonPictureViewer(
    picture: BridgePersonPicture,
    onClose: () -> Unit,
    onUseAsMain: () -> Unit,
    onRemove: () -> Unit,
) {
    Column(modifier = Modifier.fillMaxSize().background(BaeTheme.colors.imageViewer)) {
        Row(modifier = Modifier.fillMaxWidth().padding(horizontal = ThemeSpace.inline)) {
            AndroidIconButton(
                SymbolIcons.Close,
                stringResource(R.string.close),
                onClick = onClose,
                tone = IconTone.ON_FILL,
            )
        }
        BoxWithConstraints(modifier = Modifier.weight(1f).fillMaxWidth(), contentAlignment = Alignment.Center) {
            PictureTile(picture = picture.image, size = maxWidth)
        }
        Text(
            text = stringResource(R.string.person_pictures_kept_where),
            style = ThemeText.detail.style,
            color = BaeTheme.colors.onFillSecondary,
            modifier = Modifier.padding(ThemeSpace.edge),
        )
        Row(
            modifier = Modifier.fillMaxWidth().padding(ThemeSpace.edge),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            AndroidButton(onClick = onRemove, kind = ButtonKind.TEXT, stage = true) {
                Text(stringResource(R.string.person_edit_remove))
            }
            AndroidButton(onClick = onUseAsMain, kind = ButtonKind.TEXT, stage = true, enabled = !picture.isMain) {
                Text(stringResource(R.string.person_pictures_use_as_main))
            }
        }
    }
}
