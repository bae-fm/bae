package fm.bae.app.ui.credits

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.R
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.collectShownFor
import fm.bae.app.displayError
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidSheet
import fm.bae.app.ui.components.AndroidSheetHeading
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeTrackCredits

/** The track whose Credits sheet is open: its id and its title, which head the sheet. */
data class TrackCreditsTarget(
    val trackId: String,
    val title: String,
)

/**
 * The sheet a track's Credits item opens, titled with the track's title and its number: the works the track
 * performs, then the Musicians and Production credits that cover it. It reads them live while it is open.
 */
@Composable
fun AndroidAlbumTrackCredits(
    session: OpenLibrary,
    target: TrackCreditsTarget,
    opens: DetailsOpens,
    onDismiss: () -> Unit,
) {
    val store = session.libraryQueries.trackCredits
    val query = store.collectShownFor(target.trackId)
    LaunchedEffect(target.trackId, session) { store.activate(target.trackId) }
    DisposableEffect(target.trackId, session) { onDispose { store.deactivate(target.trackId) } }

    val context = LocalContext.current
    AndroidSheet(
        onDismiss = onDismiss,
        heading = AndroidSheetHeading(target.title),
        // The credits answer after the sheet opens: the sheet's body reads them for the number and its content for
        // the credits, so the answer does not run this function.
        laterNote = {
            (query.value as? LiveQueryState.Answered)?.value?.let {
                context.getString(
                    R.string.track_one,
                    it.positionText,
                )
            }
        },
        modifier = Modifier.countsLayout("AndroidAlbumTrackCredits"),
    ) {
        val state = query.value
        val failure = (state as? LiveQueryState.Failed)?.error?.let(context::displayError)
        val credits = (state as? LiveQueryState.Answered)?.value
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

/** A track's [credits] as the sheet lists them: each section core gives, in core's order. No row names tracks. */
@Composable
fun AndroidTrackCredits(
    credits: BridgeTrackCredits,
    opens: DetailsOpens,
) {
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .verticalScroll(rememberScrollState())
                .padding(horizontal = ThemeSpace.edge)
                .countsLayout("AndroidTrackCredits"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.section),
    ) {
        credits.sections.forEach { DetailsCreditsSection(it, opens) }
    }
}
