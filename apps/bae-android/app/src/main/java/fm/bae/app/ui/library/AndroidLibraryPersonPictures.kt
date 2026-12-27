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
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import fm.bae.app.BaeLogger
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.data.LiveValue
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidSearchSection
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.LocalPickedImageDispatcher
import fm.bae.app.ui.components.readPickedImage
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.settings.SettingsRead
import fm.bae.app.ui.work.countsLayout
import fm.bae.screensubscription.UnansweredReads
import fm.bae.screensubscription.awaitAnswer
import fm.bae.screensubscription.insideAnswering
import kotlinx.coroutines.launch
import uniffi.bae_bridge_people.BridgePersonPicture
import uniffi.bae_bridge_people.BridgePersonPictures
import java.io.IOException

private val logger = BaeLogger("bae.PersonPictures")

/** The side of a picture's tile on the pictures screen. */
internal val PICTURE_TILE = 116.dp

/**
 * The action that adds a picture to [personId]: it opens the system's photo picker and keeps the picked image, the
 * person's first picture becoming their main one. A file that cannot be read is the person's to hear of.
 */
@Composable
internal fun rememberPictureAdder(
    session: OpenLibrary,
    personId: String,
): () -> Unit {
    val scope = rememberScreenScope()
    val context = LocalContext.current
    val pictureDispatcher = LocalPickedImageDispatcher.current
    val unreadable = stringResource(R.string.people_picture_unreadable)
    val picker =
        rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
            if (uri == null) return@rememberLauncherForActivityResult
            scope.launch {
                // Counted as one answer from the file's read until the keep ends, so a test's wait covers both.
                val answeringCall = scope.coroutineContext[UnansweredReads]?.newCall()
                answeringCall.awaitAnswer {
                    try {
                        val bytes = readPickedImage(context, uri, pictureDispatcher)
                        session.messages.performAndWait("keep a picture", about = personId) {
                            answeringCall.insideAnswering {
                                session.appHandle.peopleArea.keepPersonPicture(
                                    personId,
                                    bytes,
                                    null,
                                )
                            }
                        }
                    } catch (e: IOException) {
                        logger.error("could not read the picked picture", e)
                        session.messages.show(DisplayError(line = unreadable, detail = e.message))
                    }
                }
            }
        }
    return { picker.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) }
}

/**
 * The pictures screen of the person [personId]: the pictures kept for them, then each linked source's pictures as it
 * answers. The person opens a picture to make a kept one the main picture or remove it, or to keep a source's. Add
 * picture… is in the bar, and Close returns to the editor.
 */
@Composable
internal fun AndroidLibraryPersonPictures(
    session: OpenLibrary,
    personId: String,
    onClose: () -> Unit,
) {
    val read = rememberPersonRead(session, personId, "a person's pictures") { it.personPictures(personId) }
    // Derived, so that the page runs again only when the answer changes, and the grid that shows it runs for it.
    val pictures = remember(read) { derivedStateOf { read.value } }
    val sources =
        rememberPersonRead(session, personId, "a person's source pictures") { it.personSourcePictures(personId) }
    val add = rememberPictureAdder(session, personId)
    val opened = remember(personId) { mutableStateOf<ViewedPicture?>(null) }
    AndroidPictureSections(
        pictures = pictures,
        failure = { listOf(read.state, sources.state).firstNotNullOfOrNull { it as? LiveValue.Failed } },
        onRetry = {
            read.watch()
            sources.watch()
        },
        onClose = onClose,
        onAdd = add,
        onOpen = { opened.value = ViewedPicture.Kept(it) },
        sources = {
            sources.value?.let { shown ->
                SourceSections(
                    shown = shown,
                    onOpen = { source, picture, discogsPage ->
                        opened.value = ViewedPicture.Source(source, picture.url, discogsPage)
                    },
                )
            }
        },
    )
    OpenedPicture(session, personId, opened)
}

/** The viewer of the picture the person opened, while one is open. */
@Composable
private fun OpenedPicture(
    session: OpenLibrary,
    personId: String,
    opened: MutableState<ViewedPicture?>,
) {
    opened.value?.let { viewed ->
        val kept = (viewed as? ViewedPicture.Source)?.let { rememberKeptRead(session, personId, it.address) }
        AndroidPictureViewer(
            viewed = viewed,
            kept = { kept?.state },
            onRetryKept = { kept?.watch() },
            onClose = { opened.value = null },
            onAct = { act ->
                if (act != PictureAct.KEEP) opened.value = null
                session.messages.perform("${act.name} a picture", about = personId) {
                    act.run(session, personId, viewed)
                }
            },
        )
    }
}

/** One live read of whether the library keeps a copy of the source picture at [address], open while it shows. */
@Composable
private fun rememberKeptRead(
    session: OpenLibrary,
    personId: String,
    address: String,
): SettingsRead<Boolean> =
    rememberPersonRead(session, personId, "a person's kept source picture", listOf(address)) {
        it.keptSourcePicture(personId, address)
    }

/**
 * The pictures screen: Close, the title and Add picture… in its bar over the Kept section and the [sources]
 * sections, or a read's failure.
 */
@Composable
fun AndroidPictureSections(
    pictures: State<BridgePersonPictures?>,
    failure: () -> LiveValue.Failed?,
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
        modifier = Modifier.countsLayout("AndroidPictureSections"),
    ) {
        val failed = failure()
        if (failed != null) {
            ReadFailure(error = failed.error, onRetry = onRetry)
        } else {
            Column(
                modifier =
                    Modifier.fillMaxWidth().verticalScroll(rememberScrollState()).padding(bottom = ThemeSpace.edge),
            ) {
                KeptPictureGrid(pictures, onOpen)
                sources()
            }
        }
    }
}

/** The Kept heading with its count, over the kept pictures' tiles. */
@Composable
fun KeptPictureGrid(
    pictures: State<BridgePersonPictures?>,
    onOpen: (BridgePersonPicture) -> Unit,
) {
    AndroidSearchSection(
        title = stringResource(R.string.person_pictures_kept),
        count = { pictures.value?.count?.toInt() },
    )
    PictureGrid {
        pictures.value?.pictures.orEmpty().forEach { picture ->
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
fun Modifier.opens(open: () -> Unit): Modifier =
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
        modifier = Modifier.padding(horizontal = ThemeSpace.edge).countsLayout("PictureGrid"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) { content() }
}
