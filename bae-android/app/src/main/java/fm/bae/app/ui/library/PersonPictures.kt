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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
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
import fm.bae.app.data.ImageContent
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.readPickedImage
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.SettingsRead
import kotlinx.coroutines.launch
import uniffi.bae_bridge.BridgeKeptSourcePictures
import uniffi.bae_bridge.BridgePersonPicture
import uniffi.bae_bridge.BridgePersonPictures
import uniffi.bae_bridge.BridgeSourceEntry
import uniffi.bae_bridge.BridgeSourceState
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
    val sources = rememberPersonRead(session, artistId, "a person's sources") { it.personSources(artistId) }
    val add = rememberPictureAdder(session, artistId)
    var opened by remember(artistId) { mutableStateOf<ViewedPicture?>(null) }
    PersonPicturesPage(
        pictures = read.value,
        failure = read.state as? LiveValue.Failed,
        onRetry = read::watch,
        onClose = onClose,
        onAdd = add,
        onOpen = { opened = ViewedPicture.Kept(it) },
        sources = {
            sources.value?.sources.orEmpty().forEach { entry ->
                key(entry.source) {
                    SourcePictures(
                        entry = entry,
                        kept = rememberKeptRead(session, artistId, entry.addresses()).value?.kept.orEmpty(),
                        onOpen = { opened = ViewedPicture.Source(entry.source, it) },
                    )
                }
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

/** The addresses of the pictures a source's answer holds, as its section reads them. */
private fun BridgeSourceEntry.addresses(): List<String> {
    val answer = state as? BridgeSourceState.Answered
    return answer?.values?.pictures.orEmpty()
}

/** One live read of whether the library keeps a copy of each of [addresses], open while the screen shows them. */
@Composable
private fun rememberKeptRead(
    session: OpenLibrary,
    artistId: String,
    addresses: List<String>,
): SettingsRead<BridgeKeptSourcePictures> {
    val scope = rememberScreenScope()
    val read =
        remember(session, scope, artistId, addresses) {
            SettingsRead("a person's kept source pictures", session.errors, scope) {
                session.library.keptSourcePictures(artistId, addresses)
            }
        }
    DisposableEffect(read) {
        read.watch()
        onDispose { read.stop() }
    }
    return read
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
private fun Modifier.opens(open: () -> Unit): Modifier =
    pointerInput(open) { detectTapGestures { open() } }
        .semantics(mergeDescendants = false) {
            onClick {
                open()
                true
            }
        }

/** Three-wide rows of picture tiles. */
@Composable
private fun PictureGrid(content: @Composable () -> Unit) {
    FlowRow(
        modifier = Modifier.padding(horizontal = ThemeSpace.edge),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
    ) { content() }
}

/**
 * One source's section: its name and count as its answer says, then its pictures with the Kept chip on those the
 * library holds a copy of ([kept], in the order of the pictures), or the words that say why it has none.
 */
@Composable
internal fun SourcePictures(
    entry: BridgeSourceEntry,
    kept: List<Boolean>,
    onOpen: (String) -> Unit,
) {
    val name = entry.source.siteName()
    when (val state = entry.state) {
        BridgeSourceState.Asking -> {
            AndroidSearchSection(title = name)
            AndroidSpinner(
                text = stringResource(R.string.person_pictures_fetching),
                modifier = Modifier.padding(horizontal = ThemeSpace.edge),
            )
        }

        is BridgeSourceState.Answered -> {
            AndroidSearchSection(title = name, count = state.values.pictureCount.toInt())
            PictureGrid {
                state.values.pictures.forEachIndexed { index, address ->
                    PictureTile(
                        content = ImageContent.SourcePicture(address),
                        size = PICTURE_TILE,
                        chip = stringResource(R.string.person_pictures_kept).takeIf { kept.getOrNull(index) == true },
                        modifier = Modifier.opens { onOpen(address) },
                    )
                }
            }
        }

        BridgeSourceState.NeedsKey -> {
            SourceNote(stringResource(R.string.person_edit_source_needs_key))
        }

        BridgeSourceState.Unreachable -> {
            SourceNote(stringResource(R.string.person_link_unreachable, name))
        }
    }
}

/** The words that say why a source shows no pictures. */
@Composable
private fun SourceNote(words: String) {
    Text(
        text = words,
        style = ThemeText.body.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.padding(horizontal = ThemeSpace.edge),
    )
}
