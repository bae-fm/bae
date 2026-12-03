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
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.data.ImageContent
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidIconButton
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.IconTone
import uniffi.bae_bridge.BridgeFetchedSource
import uniffi.bae_bridge.BridgePersonPicture
import uniffi.bae_bridge.BridgeSourcePicture

/** A picture opened over the pictures screen: a kept one, or one a source shows. */
internal sealed interface ViewedPicture {
    class Kept(
        val picture: BridgePersonPicture,
    ) : ViewedPicture

    class Source(
        val source: BridgeFetchedSource,
        val picture: BridgeSourcePicture,
    ) : ViewedPicture
}

/** What the person does with the picture they opened. */
internal enum class PictureAct {
    USE_AS_MAIN,
    REMOVE,
    KEEP,
    ;

    suspend fun run(
        session: OpenLibrary,
        artistId: String,
        viewed: ViewedPicture,
    ) {
        when {
            this == USE_AS_MAIN && viewed is ViewedPicture.Kept -> {
                session.appHandle.setMainPersonPicture(artistId, viewed.picture.pictureId)
            }

            this == REMOVE && viewed is ViewedPicture.Kept -> {
                session.appHandle.removePersonPicture(artistId, viewed.picture.pictureId)
            }

            this == KEEP && viewed is ViewedPicture.Source -> {
                session.appHandle.keepPersonSourcePicture(artistId, viewed.picture.url)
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
 * reads Kept, off, once the library holds a copy ([kept]).
 */
@Composable
internal fun PersonPictureViewer(
    viewed: ViewedPicture,
    kept: Boolean,
    onClose: () -> Unit,
    onAct: (PictureAct) -> Unit,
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
            when (viewed) {
                is ViewedPicture.Kept -> {
                    PictureTile(picture = viewed.picture.image, size = maxWidth)
                }

                is ViewedPicture.Source -> {
                    PictureTile(content = ImageContent.SourcePicture(viewed.picture.url), size = maxWidth, chip = null)
                }
            }
        }
        Text(
            text =
                when (viewed) {
                    is ViewedPicture.Kept -> stringResource(R.string.person_pictures_kept_where)
                    is ViewedPicture.Source -> stringResource(R.string.person_pictures_from, viewed.source.siteName())
                },
            style = ThemeText.detail.style,
            color = BaeTheme.colors.onFillSecondary,
            modifier = Modifier.padding(ThemeSpace.edge),
        )
        Row(
            modifier = Modifier.fillMaxWidth().padding(ThemeSpace.edge),
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            ViewerActions(viewed, kept, onAct)
        }
    }
}

/** The actions at the foot of the viewer. */
@Composable
private fun ViewerActions(
    viewed: ViewedPicture,
    kept: Boolean,
    onAct: (PictureAct) -> Unit,
) {
    when (viewed) {
        is ViewedPicture.Kept -> {
            AndroidButton(onClick = { onAct(PictureAct.REMOVE) }, kind = ButtonKind.TEXT, stage = true) {
                Text(stringResource(R.string.person_edit_remove))
            }
            AndroidButton(
                onClick = { onAct(PictureAct.USE_AS_MAIN) },
                kind = ButtonKind.TEXT,
                stage = true,
                enabled = !viewed.picture.isMain,
            ) { Text(stringResource(R.string.person_pictures_use_as_main)) }
        }

        is ViewedPicture.Source -> {
            AndroidButton(onClick = { onAct(PictureAct.KEEP) }, kind = ButtonKind.TEXT, stage = true, enabled = !kept) {
                Text(stringResource(if (kept) R.string.person_pictures_kept else R.string.person_pictures_keep))
            }
        }
    }
}
