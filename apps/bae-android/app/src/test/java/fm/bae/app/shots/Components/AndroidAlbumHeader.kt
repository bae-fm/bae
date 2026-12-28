package fm.bae.app.shots

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.BridgeFixtures
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumpage.AlbumPage
import fm.bae.app.ui.albumpage.AndroidAlbumHeader
import fm.bae.app.ui.albumpage.AndroidLackedAlbumHeader
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import org.junit.Test
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeHearter
import uniffi.bae_bridge_albums.BridgeRater
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseChoice
import uniffi.bae_bridge_albums.BridgeReleasePlayability
import uniffi.bae_bridge_shared.BridgeDurationUnits
import uniffi.bae_bridge_shared.BridgeEditionLabel
import uniffi.bae_bridge_shared.BridgeFactTerm
import uniffi.bae_bridge_shared.BridgeOtherDevice
import uniffi.bae_bridge_shared.BridgeReleaseName
import uniffi.bae_bridge_shared.BridgeStars
import uniffi.bae_bridge_shared.BridgeTermLabel

/** The component shots of `AndroidAlbumHeader`, one for each row of its preview. */
class AndroidAlbumHeaderShots : BaeBoardShot() {
    @Test
    fun androidComponentAlbumHeaderDefault() = component("android.component.album-header.default") { Header(harborDetail) }

    @Test
    fun androidComponentAlbumHeaderRated() =
        component("android.component.album-header.rated") {
            Header(harborDetail.withRating(BridgeAlbumRating.Stars(mine = BridgeStars.FOUR, raters = listOf(BridgeRater.You))))
        }

    @Test
    fun androidComponentAlbumHeaderWithPlay() =
        component("android.component.album-header.with-play") {
            Header(harborDetail) { PlayButton() }
        }

    @Test
    fun androidComponentAlbumHeaderHeartSystem() =
        component("android.component.album-header.heart-system") {
            Header(harborDetail.withRating(BridgeAlbumRating.Heart(hearted = true, hearters = listOf(BridgeHearter.You))))
        }

    @Test
    fun androidComponentAlbumHeaderNoneSystem() =
        component("android.component.album-header.none-system") {
            Header(harborDetail.withRating(BridgeAlbumRating.Hidden))
        }

    @Test
    fun androidComponentAlbumHeaderNotOnThisDevice() =
        component("android.component.album-header.not-on-this-device") {
            Header(
                harborDetail.copy(
                    release =
                        harborRelease.copy(
                            playability = BridgeReleasePlayability.OnOtherDevice(BridgeOtherDevice.Active("Ana’s Mac")),
                            offersPlayback = false,
                        ),
                ),
            )
        }

    @Test
    fun androidComponentAlbumHeaderNotInLibrary() =
        component("android.component.album-header.not-in-library") {
            Covers {
                InScreenColumn(ThemeSpace.edge) {
                    AndroidLackedAlbumHeader(
                        title = "Low Tide Hours",
                        artist = "Mara Quill",
                        year = 1992,
                        coverUrl = "https://example.test/Low Tide Hours",
                        onViewInLibrary = null,
                    )
                }
            }
        }

    @Test
    fun androidComponentAlbumHeaderTwoLineTitle() =
        component("android.component.album-header.two-line-title") {
            Header(
                harborDetail.copy(
                    head = harborDetail.head.copy(album = harborDetail.album.copy(title = "Low Tide Hours and Other Harbor Songs")),
                ),
            )
        }

    @Test
    fun androidComponentAlbumHeaderTwoReleases() =
        component("android.component.album-header.two-releases") {
            Header(twoReleases(harborRelease.copy(name = BridgeReleaseName.Named("CD"))))
        }

    @Test
    fun androidComponentAlbumHeaderLongWords() =
        component("android.component.album-header.long-words") {
            val release = harborRelease.copy(name = BridgeReleaseName.Named("LP · 2014 reissue"))
            val detail = twoReleases(release)
            Header(
                detail.copy(
                    head =
                        detail.head.copy(
                            album =
                                detail.album.copy(
                                    title = "Low Tide Hours and Other Songs from the Harbor",
                                    artistLine = creditLineNamed("Mara Quill and the Saltmarsh Brass Ensemble"),
                                ),
                        ),
                ),
            )
        }
}

@Composable
private fun PlayButton() = AndroidButton(onClick = {}, modifier = Modifier.fillMaxWidth()) { Text(stringResource(R.string.play)) }

/** [release] shown first of the album's two releases. */
private fun twoReleases(release: BridgeRelease): AlbumPage =
    harborDetail.copy(
        choices =
            harborDetail.choices.copy(
                releases =
                    listOf(
                        BridgeReleaseChoice(id = release.id, name = release.name, holdsCurrentTrack = false),
                        BridgeReleaseChoice(id = "rel-other", name = BridgeReleaseName.Named("LP"), holdsCurrentTrack = false),
                    ),
                showsReleaseChoices = true,
            ),
        release = release,
    )

private fun AlbumPage.withRating(rating: BridgeAlbumRating): AlbumPage = copy(head = head.copy(rating = rating))

@Composable
private fun Header(
    detail: AlbumPage,
    actions: @Composable () -> Unit = {},
) = Covers {
    InScreenColumn(ThemeSpace.edge) {
        AndroidAlbumHeader(
            detail = detail,
            cover = detail.shownRelease.cover,
            galleryItemCount = 0u,
            onShowGallery = {},
            onShowWhere = {},
            onSelectRelease = {},
            shownRating = { detail.rating },
            actions = actions,
        )
    }
}

private val us = BridgeFactTerm.Worded(BridgeTermLabel.Localized("core.pressing.country.us"))
private val cd = BridgeFactTerm.Worded(BridgeTermLabel.Verbatim("CD"))

/** Low Tide Hours as the design system's previews pressed it: a 1992 CD on Harbor Records. */
internal val harborRelease: BridgeRelease =
    PreviewData.release().let { release ->
        release.copy(
            cover = PreviewData.imageRef("Low Tide Hours"),
            editionTerms =
                listOf(
                    BridgeFactTerm.Labels(
                        listOf(BridgeEditionLabel(name = "Harbor Records", catalogNumbers = listOf("HR-1042"))),
                    ),
                    us,
                ),
            mediaTerms = listOf(cd),
            totalDuration = BridgeDurationUnits.MinutesOnly(52u),
        )
    }

internal val harborDetail: AlbumPage =
    BridgeFixtures.albumDetail(
        PreviewData.album(title = "Low Tide Hours", year = 1992, artistNames = "Mara Quill"),
        releases = listOf(harborRelease),
        trackGroups = listOf(PreviewData.trackGroup()),
    )
