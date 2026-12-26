package fm.bae.app.ui.tracks

import fm.bae.app.session.OpenLibrary

/**
 * Adds the track [trackId] to Up Next with [command], which [operation], text from the code, names. The
 * snackbar confirms how many tracks the command added.
 */
fun OpenLibrary.runTrackQueueCommand(
    trackId: String,
    operation: String,
    command: suspend (List<String>) -> UInt,
) {
    messages.perform(operation, about = trackId) {
        playback.onTracksAdded(command(listOf(trackId)).toInt())
    }
}
