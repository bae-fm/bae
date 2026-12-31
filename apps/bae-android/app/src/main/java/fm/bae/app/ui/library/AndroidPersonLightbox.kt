package fm.bae.app.ui.library

import android.content.Context
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.ImageContent
import fm.bae.app.data.LiveValue
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.albumpage.GalleryGroup
import fm.bae.app.ui.albumpage.GalleryPager
import fm.bae.app.ui.albumpage.GalleryPicture
import fm.bae.app.ui.albumpage.GalleryPictures
import fm.bae.app.ui.albumpage.LightboxDialog
import fm.bae.app.ui.albumpage.LightboxDiscogsLine
import fm.bae.app.ui.albumpage.LightboxFace
import fm.bae.app.ui.albumpage.LightboxStage
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.ErrorAction
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeFetchedSource
import uniffi.bae_bridge_people.BridgePersonGallery
import uniffi.bae_bridge_people.BridgePersonGalleryGroup
import uniffi.bae_bridge_people.BridgePersonGalleryImage
import uniffi.bae_bridge_people.BridgePersonGalleryPicture
import uniffi.bae_bridge_shared.bridgeDiscogsDataNotice

/** The lightbox of [personId]'s pictures over their page, with core's read of them open while it shows. */
@Composable
internal fun PersonPicturesOpen(
    session: OpenLibrary,
    personId: String,
    name: String,
    onDismiss: () -> Unit,
) {
    val read = rememberPersonRead(session, personId, "a person's lightbox") { it.personGallery(personId) }
    LightboxDialog(onDismiss) {
        AndroidPersonLightbox(name = name, gallery = { read.state }, onRetry = read::watch, onDismiss = onDismiss)
    }
}

/**
 * The pictures of the person [name] on the dark backdrop, as a release's in `AndroidLightbox`: the ones the library
 * keeps, then each source's, which [gallery] returns as core has them. With no picture yet it shows a spinner, and with
 * none to come the words that say why, over Done.
 */
@Composable
fun AndroidPersonLightbox(
    name: String,
    gallery: () -> LiveValue<BridgePersonGallery>?,
    onRetry: () -> Unit,
    onDismiss: () -> Unit,
) = LightboxStage(onDismiss, modifier = Modifier.countsLayout("AndroidPersonLightbox")) {
    when (val read = gallery()) {
        is LiveValue.Failed -> {
            LightboxFace(label = null, onDismiss = onDismiss) {
                AndroidNotice(
                    title = stringResource(R.string.image_load_failed),
                    advice = null,
                    error = read.error,
                    look = NoticeLook.STAGE,
                    action = read.error.retryAction(onClick = onRetry),
                )
            }
        }

        null -> {
            PersonLightboxWait(onDismiss)
        }

        is LiveValue.Current -> {
            PersonLightboxContent(name, read.value, onDismiss)
        }
    }
}

/** What core has of the person's pictures: the pictures, the wait for the first, or why there is none. */
@Composable
private fun PersonLightboxContent(
    name: String,
    gallery: BridgePersonGallery,
    onDismiss: () -> Unit,
) {
    val context = LocalContext.current
    when (gallery) {
        is BridgePersonGallery.Pictures -> {
            PersonLightboxPictures(gallery, onDismiss, modifier = Modifier.countsLayout("PersonLightboxContent"))
        }

        BridgePersonGallery.Waiting -> {
            PersonLightboxWait(onDismiss, modifier = Modifier.countsLayout("PersonLightboxContent"))
        }

        is BridgePersonGallery.Unreachable -> {
            val sources = gallery.sources.map { it.siteName() }.orLine()
            PersonLightboxMessage(
                title = context.coreString("ui.person.lightbox.unreachable", mapOf("sources" to sources)),
                detail = null,
                onDismiss = onDismiss,
                modifier = Modifier.countsLayout("PersonLightboxContent"),
            )
        }

        BridgePersonGallery.DiscogsNeedsKey -> {
            PersonLightboxMessage(
                title = BridgeFetchedSource.DISCOGS.siteName(),
                detail = context.coreString("ui.person.lightbox.needs_key"),
                onDismiss = onDismiss,
                modifier = Modifier.countsLayout("PersonLightboxContent"),
            )
        }

        BridgePersonGallery.NoPictures -> {
            PersonLightboxMessage(
                title = context.coreString("ui.person.lightbox.none", mapOf("person" to name)),
                detail = null,
                onDismiss = onDismiss,
                modifier = Modifier.countsLayout("PersonLightboxContent"),
            )
        }
    }
}

/** The spinner while core has no picture and still asks a source. */
@Composable
private fun PersonLightboxWait(
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
) {
    LightboxFace(label = null, onDismiss = onDismiss, modifier = modifier.countsLayout("PersonLightboxWait")) {
        AndroidSpinner(color = BaeTheme.colors.onFill)
    }
}

/** The words in place of the pictures, over Done. */
@Composable
private fun PersonLightboxMessage(
    title: String,
    detail: String?,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
) {
    LightboxFace(label = null, onDismiss = onDismiss, modifier = modifier.countsLayout("PersonLightboxMessage")) {
        AndroidNotice(
            title = title,
            advice = detail,
            error = null,
            tone = StatusTone.NEUTRAL,
            look = NoticeLook.STAGE,
            action = ErrorAction(stringResource(R.string.done), onClick = onDismiss),
        )
    }
}

/**
 * The pictures of [gallery], opening on the one core names. The lightbox stays on the picture the person looks at while
 * core lists it, and goes back to the one core names when core no longer does.
 */
@Composable
private fun PersonLightboxPictures(
    gallery: BridgePersonGallery.Pictures,
    onDismiss: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val context = LocalContext.current
    val pictures = remember(gallery, context) { GalleryPictures(gallery.groups.map { context.galleryGroup(it) }) }
    var chosen by remember { mutableStateOf(gallery.opensOn.id) }
    val listed = gallery.groups.flatMap { it.pictures() }
    val shown = listed.firstOrNull { it.id == chosen } ?: gallery.opensOn
    val page = listed.indexOfFirst { it.id == shown.id }
    LightboxFace(
        label = context.caption(shown),
        onDismiss = onDismiss,
        modifier = modifier.countsLayout("PersonLightboxPictures"),
    ) {
        PersonLightboxPager(
            pictures = pictures,
            page = page,
            discogs =
                if (gallery.keepsDiscogsLine) {
                    LightboxDiscogsLine(
                        bridgeDiscogsDataNotice(),
                        shown.discogsPage,
                    )
                } else {
                    null
                },
            showsStrip = gallery.showsStrip,
            onShow = { chosen = it },
        )
    }
}

/** The pager over [pictures] on the picture at [page], and at the foot its caption and the strip. */
@Composable
private fun BoxScope.PersonLightboxPager(
    pictures: GalleryPictures<String>,
    page: Int,
    discogs: LightboxDiscogsLine?,
    showsStrip: Boolean,
    onShow: (String) -> Unit,
) {
    val shown = pictures.pictures[page]
    val pager = rememberPagerState(page) { pictures.pictures.size }
    LaunchedEffect(shown.key) {
        onShow(shown.key)
        // The pager is on another picture only when core no longer lists the one the person looked at.
        if (pictures.pictures.getOrNull(pager.settledPage)?.key != shown.key) pager.scrollToPage(page)
    }
    GalleryPager(
        pager = pager,
        pictures = pictures,
        shown = shown,
        discogs = discogs,
        showsStrip = showsStrip,
        onFocus = onShow,
        pageKey = { pictures.pictures[it].key },
    )
}

/** The group's pictures; none while its source is still asked. */
private fun BridgePersonGalleryGroup.pictures(): List<BridgePersonGalleryPicture> =
    when (this) {
        is BridgePersonGalleryGroup.Library -> pictures
        is BridgePersonGalleryGroup.Source -> pictures
        is BridgePersonGalleryGroup.Waiting -> emptyList()
    }

/** The pictures from one place, under the words that name it. */
private fun Context.galleryGroup(group: BridgePersonGalleryGroup): GalleryGroup<String> =
    GalleryGroup(
        name =
            when (group) {
                is BridgePersonGalleryGroup.Library -> coreString("ui.person.lightbox.kept")
                is BridgePersonGalleryGroup.Source -> siteName(group.source)
                is BridgePersonGalleryGroup.Waiting -> siteName(group.source)
            },
        pictures =
            group.pictures().map { picture ->
                GalleryPicture(
                    key = picture.id,
                    name = caption(picture),
                    content =
                        when (val image = picture.image) {
                            is BridgePersonGalleryImage.Kept -> ImageContent.LibraryImage(image.image)
                            is BridgePersonGalleryImage.Source -> ImageContent.SourcePicture(image.url)
                        },
                )
            },
        waiting = group is BridgePersonGalleryGroup.Waiting,
    )

/** Where the picture is from, as the caption and a screen reader say it. */
private fun Context.caption(picture: BridgePersonGalleryPicture): String =
    when (val image = picture.image) {
        is BridgePersonGalleryImage.Kept -> {
            coreString("ui.person.lightbox.kept.caption")
        }

        is BridgePersonGalleryImage.Source -> {
            coreString("ui.person.lightbox.source.caption", mapOf("source" to siteName(image.source)))
        }
    }
