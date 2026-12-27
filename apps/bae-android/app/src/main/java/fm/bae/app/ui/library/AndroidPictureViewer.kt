package fm.bae.app.ui.library

import android.net.Uri
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.data.ImageContent
import fm.bae.app.data.LiveValue
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.ButtonAlign
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.ButtonTone
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.components.ImageSlot
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgePersonPicture
import uniffi.bae_bridge_shared.bridgeDiscogsDataNotice

/** The viewer's controls sit 48 points from its top and bottom edges. */
private val VIEWER_INSET = 48.dp

/** A picture opened over the pictures screen: a kept one, or one a source shows. */
sealed interface ViewedPicture {
    class Kept(
        val picture: BridgePersonPicture,
    ) : ViewedPicture

    class Source(
        val source: BridgeFetchedSource,
        val address: String,
        /** The page its Discogs data notice opens, for a picture from Discogs. */
        val discogsPage: Uri?,
    ) : ViewedPicture
}

/** What the person does with the picture they opened. */
enum class PictureAct {
    USE_AS_MAIN,
    REMOVE,
    KEEP,
    ;

    suspend fun run(
        session: OpenLibrary,
        personId: String,
        viewed: ViewedPicture,
    ) {
        when {
            this == USE_AS_MAIN && viewed is ViewedPicture.Kept -> {
                session.appHandle.peopleArea.setMainPersonPicture(personId, viewed.picture.pictureId)
            }

            this == REMOVE && viewed is ViewedPicture.Kept -> {
                session.appHandle.peopleArea.removePersonPicture(personId, viewed.picture.pictureId)
            }

            this == KEEP && viewed is ViewedPicture.Source -> {
                session.appHandle.peopleArea.keepPersonSourcePicture(personId, viewed.address)
            }

            else -> {
                error("$this is no action of that picture")
            }
        }
    }
}

/**
 * One picture over black, filling the screen's width, with where it is from under it and its actions at the foot: a
 * kept picture offers Remove and Use as main, which the main picture lacks, and a source's picture offers Keep, which
 * reads Kept, off, once the library holds a copy ([kept] reads that, and a failed read shows with Retry). A picture
 * from Discogs has Discogs' data notice under it, whose words [discogsDataNotice] gives.
 */
@Composable
fun AndroidPictureViewer(
    viewed: ViewedPicture,
    kept: () -> LiveValue<Boolean>?,
    onRetryKept: () -> Unit,
    onClose: () -> Unit,
    onAct: (PictureAct) -> Unit,
    discogsDataNotice: () -> String = ::bridgeDiscogsDataNotice,
) {
    val actionsArrangement = if (viewed is ViewedPicture.Kept) Arrangement.SpaceBetween else Arrangement.Center
    Layout(
        content = {
            AndroidIconButton(
                SymbolIcons.Close,
                stringResource(R.string.close),
                onClick = onClose,
                modifier = Modifier.padding(start = ThemeSpace.related, top = VIEWER_INSET),
                tone = IconTone.ON_FILL,
            )
            ViewerPicture(viewed, discogsDataNotice)
            Row(
                modifier =
                    Modifier
                        .fillMaxWidth()
                        .padding(start = ThemeSpace.edge, end = ThemeSpace.edge, bottom = VIEWER_INSET),
                horizontalArrangement = actionsArrangement,
            ) {
                ViewerActions(viewed, kept, onRetryKept, onAct)
            }
        },
        modifier =
            Modifier
                .fillMaxSize()
                .background(BaeTheme.colors.imageViewer)
                .verticalScroll(rememberScrollState())
                .countsLayout("AndroidPictureViewer"),
    ) { (close, picture, footer), constraints ->
        val loose = constraints.copy(minWidth = 0, minHeight = 0)
        val closeArea = close.measure(loose)
        val pictureArea = picture.measure(loose)
        val footerArea = footer.measure(loose)
        val width = maxOf(constraints.minWidth, closeArea.width, pictureArea.width, footerArea.width)
        val height = maxOf(constraints.minHeight, closeArea.height + pictureArea.height + footerArea.height)
        val footerTop = height - footerArea.height
        val pictureTop = ((height - pictureArea.height) / 2).coerceIn(closeArea.height, footerTop - pictureArea.height)
        layout(width, height) {
            closeArea.placeRelative(0, 0)
            pictureArea.placeRelative(0, pictureTop)
            footerArea.placeRelative(0, footerTop)
        }
    }
}

/** The picture and its source caption stay together at the center of the viewer. */
@Composable
private fun ViewerPicture(
    viewed: ViewedPicture,
    discogsDataNotice: () -> String,
) {
    Column(
        modifier = Modifier.fillMaxWidth().countsLayout("ViewerPicture"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
    ) {
        ImageSlot(
            content =
                when (viewed) {
                    is ViewedPicture.Kept -> viewed.picture.image?.let { ImageContent.LibraryImage(it) }
                    is ViewedPicture.Source -> ImageContent.SourcePicture(viewed.address)
                },
            cornerRadius = ThemeRadius.artwork,
            iconPadding = ThemeSpace.edge,
            modifier = Modifier.fillMaxWidth().aspectRatio(1f),
        )
        ViewerCaption(viewed, discogsDataNotice)
    }
}

/**
 * Where the picture is from, and Discogs' data notice under a picture from Discogs. For a source's picture from Discogs
 * the notice stands in place of that line; Keep says it is not kept.
 */
@Composable
private fun ColumnScope.ViewerCaption(
    viewed: ViewedPicture,
    discogsDataNotice: () -> String,
) {
    val discogsPage =
        when (viewed) {
            is ViewedPicture.Kept -> viewed.picture.discogsPage
            is ViewedPicture.Source -> viewed.discogsPage
        }
    val words =
        when (viewed) {
            is ViewedPicture.Kept -> {
                stringResource(R.string.person_pictures_kept_where)
            }

            is ViewedPicture.Source -> {
                if (discogsPage ==
                    null
                ) {
                    stringResource(R.string.person_pictures_from, viewed.source.siteName())
                } else {
                    null
                }
            }
        }
    val side = if (viewed is ViewedPicture.Kept) Alignment.Start else Alignment.CenterHorizontally
    Column(
        modifier = Modifier.align(side).countsLayout("ViewerCaption"),
        horizontalAlignment = side,
    ) {
        if (words != null) {
            Text(
                text = words,
                style = ThemeText.detail.style,
                color = BaeTheme.colors.onFillSecondary,
                modifier =
                    if (viewed is ViewedPicture.Kept) Modifier.padding(horizontal = ThemeSpace.edge) else Modifier,
            )
        }
        discogsPage?.let { AndroidDiscogsDataNotice(words = discogsDataNotice(), page = it, onStage = true) }
    }
}

/** The actions at the foot of the viewer. */
@Composable
private fun ViewerActions(
    viewed: ViewedPicture,
    kept: () -> LiveValue<Boolean>?,
    onRetryKept: () -> Unit,
    onAct: (PictureAct) -> Unit,
) {
    when (viewed) {
        is ViewedPicture.Kept -> {
            AndroidButton(
                onClick = { onAct(PictureAct.REMOVE) },
                kind = ButtonKind.TEXT,
                tone = ButtonTone.DESTRUCTIVE,
                alignTo = ButtonAlign.TEXT,
                stage = true,
            ) {
                Text(stringResource(R.string.person_edit_remove))
            }
            AndroidButton(
                onClick = { onAct(PictureAct.USE_AS_MAIN) },
                kind = ButtonKind.TEXT,
                tone = ButtonTone.NEUTRAL,
                stage = true,
                enabled = !viewed.picture.isMain,
            ) { Text(stringResource(R.string.person_pictures_use_as_main)) }
        }

        is ViewedPicture.Source -> {
            when (val state = kept()) {
                is LiveValue.Failed -> {
                    ReadFailure(error = state.error, onRetry = onRetryKept)
                }

                else -> {
                    val isKept = (state as? LiveValue.Current)?.value
                    AndroidButton(
                        onClick = { onAct(PictureAct.KEEP) },
                        kind = ButtonKind.TEXT,
                        stage = true,
                        enabled = isKept == false,
                    ) {
                        Text(
                            stringResource(
                                if (isKept == true) R.string.person_pictures_kept else R.string.person_pictures_keep,
                            ),
                        )
                    }
                }
            }
        }
    }
}
