package fm.bae.app.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.data.ImageContent
import fm.bae.app.data.LiveValue
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.ButtonAlign
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.ButtonTone
import fm.bae.app.ui.components.IconTone
import fm.bae.app.ui.settings.ReadFailure
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgePersonPicture

/** The viewer's controls sit 48 points from its top and bottom edges. */
private val VIEWER_INSET = 48.dp
private val VIEWER_CONTROL_HEIGHT = 48.dp

/** A picture opened over the pictures screen: a kept one, or one a source shows. */
sealed interface ViewedPicture {
    class Kept(
        val picture: BridgePersonPicture,
    ) : ViewedPicture

    class Source(
        val source: BridgeFetchedSource,
        val address: String,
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
 * reads Kept, off, once the library holds a copy ([kept] reads that, and a failed read shows with Retry).
 */
@Composable
fun PersonPictureViewer(
    viewed: ViewedPicture,
    kept: () -> LiveValue<Boolean>?,
    onRetryKept: () -> Unit,
    onClose: () -> Unit,
    onAct: (PictureAct) -> Unit,
) {
    BoxWithConstraints(
        modifier =
            Modifier
                .fillMaxSize()
                .background(BaeTheme.colors.imageViewer)
                .countsLayout("PersonPictureViewer"),
    ) {
        val controlSpace = VIEWER_INSET + VIEWER_CONTROL_HEIGHT
        val pictureSize = minOf(maxWidth, (maxHeight - controlSpace * 2 - ThemeSpace.page).coerceAtLeast(0.dp))
        AndroidIconButton(
            SymbolIcons.Close,
            stringResource(R.string.close),
            onClick = onClose,
            modifier = Modifier.align(Alignment.TopStart).padding(start = ThemeSpace.group, top = VIEWER_INSET),
            tone = IconTone.ON_FILL,
        )
        ViewerPicture(
            viewed = viewed,
            size = pictureSize,
            modifier = Modifier.align(Alignment.Center).fillMaxWidth(),
        )
        Row(
            modifier =
                Modifier
                    .align(Alignment.BottomCenter)
                    .fillMaxWidth()
                    .padding(start = ThemeSpace.edge, end = ThemeSpace.edge, bottom = VIEWER_INSET),
            horizontalArrangement = if (viewed is ViewedPicture.Kept) Arrangement.SpaceBetween else Arrangement.Center,
        ) {
            ViewerActions(viewed, kept, onRetryKept, onAct)
        }
    }
}

/** The picture and its source caption stay together at the center of the viewer. */
@Composable
private fun ViewerPicture(
    viewed: ViewedPicture,
    size: Dp,
    modifier: Modifier,
) {
    Column(
        modifier = modifier.countsLayout("ViewerPicture"),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
    ) {
        val caption =
            when (viewed) {
                is ViewedPicture.Kept -> {
                    PictureTile(picture = viewed.picture.image, size = size)
                    stringResource(R.string.person_pictures_kept_where)
                }

                is ViewedPicture.Source -> {
                    PictureTile(content = ImageContent.SourcePicture(viewed.address), size = size)
                    stringResource(R.string.person_pictures_from, viewed.source.siteName())
                }
            }
        Text(
            text = caption,
            style = ThemeText.detail.style,
            color = BaeTheme.colors.onFillSecondary,
            modifier =
                if (viewed is ViewedPicture.Kept) {
                    Modifier.align(Alignment.Start).padding(horizontal = ThemeSpace.edge)
                } else {
                    Modifier
                },
        )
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
