package fm.bae.app.ui.library

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.FlowRow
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
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.readPickedImage
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.SettingsRead
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeKeptSourcePictures
import uniffi.bae_bridge.BridgePersonPicture
import uniffi.bae_bridge.BridgePersonPictures
import java.io.IOException

private val logger = BaeLogger("bae.PersonPictures")

/** The side of a picture's tile on the pictures screen. */
internal val PICTURE_TILE = 116.dp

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
 * The pictures screen of the person [artistId]: the pictures kept for them, then each linked source's pictures as it
 * answers. The person opens a picture to make a kept one the main picture or remove it, or to keep a source's. Add
 * picture… is in the bar, and Close returns to the editor.
 */
@Composable
internal fun PersonPicturesScreen(
    session: OpenLibrary,
    artistId: String,
    onClose: () -> Unit,
) {
    val read = rememberPersonRead(session, artistId, "a person's pictures") { it.personPictures(artistId) }
    val sources =
        rememberPersonRead(session, artistId, "a person's source pictures") { it.personSourcePictures(artistId) }
    val add = rememberPictureAdder(session, artistId)
    var opened by remember(artistId) { mutableStateOf<ViewedPicture?>(null) }
    PersonPicturesPage(
        pictures = read.value,
        failure = listOf(read.state, sources.state).firstNotNullOfOrNull { it as? LiveValue.Failed },
        onRetry = {
            read.watch()
            sources.watch()
        },
        onClose = onClose,
        onAdd = add,
        onOpen = { opened = ViewedPicture.Kept(it) },
        sources = {
            sources.value?.let { shown ->
                SourceSections(
                    shown = shown,
                    kept = { rememberKeptRead(session, artistId, it.addresses()).value?.kept.orEmpty() },
                    onOpen = { source, address -> opened = ViewedPicture.Source(source, address) },
                )
            }
        },
    )
    opened?.let { viewed ->
        PersonPictureViewer(
            viewed = viewed,
            kept =
                (viewed as? ViewedPicture.Source)
                    ?.let { rememberKeptRead(session, artistId, listOf(it.address)) }
                    ?.value
                    ?.kept
                    ?.firstOrNull() == true,
            onClose = { opened = null },
            onAct = { act ->
                if (act != PictureAct.KEEP) opened = null
                session.messages.perform("${act.name} a picture of $artistId") { act.run(session, artistId, viewed) }
            },
        )
    }
}

/** One live read of whether the library keeps a copy of each of [addresses], open while the screen shows them. */
@Composable
private fun rememberKeptRead(
    session: OpenLibrary,
    artistId: String,
    addresses: List<String>,
): SettingsRead<BridgeKeptSourcePictures> =
    rememberPersonRead(session, artistId, "a person's kept source pictures", listOf(addresses)) {
        it.keptSourcePictures(artistId, addresses)
    }

/**
 * The pictures screen: Close, the title and Add picture… in its bar over the Kept section and the [sources]
 * sections, or a read's failure.
 */
@Composable
internal fun PersonPicturesPage(
    pictures: BridgePersonPictures?,
    failure: LiveValue.Failed?,
    onRetry: () -> Unit,
    onClose: () -> Unit,
    onAdd: () -> Unit,
    onOpen: (BridgePersonPicture) -> Unit,
    sources: @Composable ColumnScope.() -> Unit,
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
            Column(
                modifier =
                    Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(vertical = ThemeSpace.edge),
                verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
            ) {
                KeptPictureGrid(pictures, onOpen)
                sources()
            }
        }
    }
}

/** The Kept heading with its count, over the kept pictures' tiles. */
@Composable
internal fun KeptPictureGrid(
    pictures: BridgePersonPictures?,
    onOpen: (BridgePersonPicture) -> Unit,
) {
    AndroidSearchSection(title = stringResource(R.string.person_pictures_kept), count = pictures?.count?.toInt())
    PictureGrid {
        pictures?.pictures.orEmpty().forEach { picture ->
            PictureTile(
                picture = picture.image,
                size = PICTURE_TILE,
                main = picture.isMain,
                modifier = Modifier.opens { onOpen(picture) },
            )
        }
    }
}

/** A tap that opens a picture, which leaves the tile's own words, such as its chip, as they are. */
internal fun Modifier.opens(open: () -> Unit): Modifier =
    pointerInput(open) { detectTapGestures { open() } }
        .semantics(mergeDescendants = false) {
            onClick {
                open()
                true
            }
        }

/** Three-wide rows of picture tiles. */
@Composable
internal fun PictureGrid(content: @Composable () -> Unit) {
    FlowRow(
        modifier = Modifier.padding(horizontal = ThemeSpace.edge),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
    ) { content() }
}
