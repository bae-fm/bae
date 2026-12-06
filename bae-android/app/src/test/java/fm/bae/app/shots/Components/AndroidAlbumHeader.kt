package fm.bae.app.shots

import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.albumdetail.AlbumPage
import fm.bae.app.ui.albumdetail.AndroidAlbumHeader
import fm.bae.app.ui.components.AndroidButton
import org.junit.Test
import uniffi.bae_bridge.BridgeAlbumRating
import uniffi.bae_bridge.BridgeDurationUnits
import uniffi.bae_bridge.BridgeEditionLabel
import uniffi.bae_bridge.BridgeFactTerm
import uniffi.bae_bridge.BridgeHearter
import uniffi.bae_bridge.BridgeMediaCount
import uniffi.bae_bridge.BridgeMedium
import uniffi.bae_bridge.BridgeOtherDevice
import uniffi.bae_bridge.BridgeRater
import uniffi.bae_bridge.BridgeRelease
import uniffi.bae_bridge.BridgeReleaseArea
import uniffi.bae_bridge.BridgeReleaseChoice
import uniffi.bae_bridge.BridgeReleaseName
import uniffi.bae_bridge.BridgeReleasePlayability
import uniffi.bae_bridge.BridgeStars
import uniffi.bae_bridge.BridgeTermLabel

/** The component shots of `AndroidAlbumHeader`, one for each row of its preview. */
class AndroidAlbumHeaderShots : BaeBoardShot() {
    @Test
    fun androidComponentAlbumHeaderDefault() = component("android.component.album-header.default") { Header(harborDetail) }

    @Test
    fun androidComponentAlbumHeaderRated() =
        component("android.component.album-header.rated") {
            Header(harborDetail.copy(rating = BridgeAlbumRating.Stars(mine = BridgeStars.FOUR, raters = listOf(BridgeRater.You))))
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
    fun androidComponentAlbumHeaderTwoReleases() =
        component("android.component.album-header.two-releases") {
            Header(twoReleases(harborRelease.copy(name = BridgeReleaseName.Named("CD")))) { PlayButton() }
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
            ) { PlayButton() }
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
                        BridgeReleaseChoice(id = release.id, name = release.name),
                        BridgeReleaseChoice(id = "rel-other", name = BridgeReleaseName.Named("LP")),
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
            facts = release.facts.copy(area = BridgeReleaseArea.Country("US"), media = listOf(BridgeMediaCount(BridgeMedium.CD, 1u))),
            mediaTerms = listOf(cd),
            totalDuration = BridgeDurationUnits.MinutesOnly(52u),
        )
    }

internal val harborDetail: AlbumPage =
    PreviewData.albumDetail(
        PreviewData.album(title = "Low Tide Hours", year = 1992, artistNames = "Mara Quill"),
        releases = listOf(harborRelease),
    )
