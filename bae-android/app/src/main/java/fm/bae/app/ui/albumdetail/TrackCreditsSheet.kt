package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.OpenLibrary
import fm.bae.app.R
import fm.bae.app.data.LiveQueryState
import fm.bae.app.displayError
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidSheet
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.retryAction
import uniffi.bae_bridge.BridgeTrackCredits

/** The track whose Credits sheet is open: its id, its title and its number, which head the sheet. */
internal data class TrackCreditsTarget(
    val trackId: String,
    val title: String,
    val position: String,
)

/**
 * The sheet a track's Credits item opens, titled with the track's title and its number: the works the track
 * performs, then the Musicians and Production credits that cover it. It reads them live while it is open.
 */
@Composable
internal fun TrackCreditsSheet(
    session: OpenLibrary,
    target: TrackCreditsTarget,
    opens: DetailsOpens,
    onDismiss: () -> Unit,
) {
    val store = session.libraryQueries.trackCredits
    val query by store.state.collectAsState()
    LaunchedEffect(target.trackId, session) { store.activate(target.trackId) }
    DisposableEffect(target.trackId, session) { onDispose { store.deactivate(target.trackId) } }

    val context = LocalContext.current
    val failure = (query as? LiveQueryState.Failed)?.error?.let(context::displayError)
    val credits = (query as? LiveQueryState.Answered)?.value
    AndroidSheet(
        onDismiss = onDismiss,
        heading = AndroidSheetHeading(target.title, context.getString(R.string.track_one, target.position)),
    ) {
        when {
            credits != null -> {
                AndroidTrackCredits(credits, opens)
            }

            failure != null -> {
                AndroidNotice(
                    error = failure,
                    modifier = Modifier.padding(horizontal = ThemeSpace.edge),
                    action = failure.retryAction(onClick = store::retry),
                )
            }

            // The read answers a track the library no longer holds with nothing, and a track not yet read with
            // nothing too: the sheet waits on a spinner until either.
            else -> {
                AndroidSpinner(modifier = Modifier.padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.group))
            }
        }
    }
}

/**
 * A track's [credits] as the sheet lists them, which core grouped: the works the track performs, each with its
 * composers, then the Musicians and Production credits that cover it. No row names tracks.
 */
@Composable
internal fun AndroidTrackCredits(
    credits: BridgeTrackCredits,
    opens: DetailsOpens,
) {
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = ThemeSpace.edge),
    ) {
        if (credits.works.isNotEmpty()) {
            val heading = if (credits.works.size == 1) R.string.release_details_work else R.string.search_section_works
            DetailsSection(stringResource(heading)) {
                credits.works.forEach { work ->
                    DetailsRow(
                        name = workTitle(work.title, work.workId, opens.work),
                        role = linkedNames(work.composers, opens.person).takeIf { work.composers.isNotEmpty() },
                        tracks = null,
                    )
                }
            }
            Spacer(modifier = Modifier.height(ThemeSpace.section))
        }
        if (credits.musicians.isNotEmpty()) {
            DetailsSection(stringResource(R.string.release_details_musicians)) {
                DetailsCredits(credits.musicians, opens, showsTracks = false)
            }
            Spacer(modifier = Modifier.height(ThemeSpace.section))
        }
        if (credits.production.isNotEmpty()) {
            DetailsSection(stringResource(R.string.release_details_production)) {
                DetailsCredits(credits.production, opens, showsTracks = false)
            }
        }
    }
}
