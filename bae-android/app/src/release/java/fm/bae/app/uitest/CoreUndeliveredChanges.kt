package fm.bae.app.uitest

import uniffi.bae_bridge.AppHandle

/**
 * A release build's core counts no undelivered changes, and a release build keeps no [fm.bae.app.CoreWaits] to ask
 * for the count ([fm.bae.app.session.BaeApp.coreWaits]).
 */
@Suppress("UnusedParameter")
fun coreUndeliveredChanges(library: AppHandle): ULong = error("a release build counts no undelivered changes and keeps no CoreWaits")

/** A release build's core counts no work of its own, as it counts no undelivered changes. */
@Suppress("UnusedParameter")
fun coreWorks(library: AppHandle): ULong = error("a release build counts no work of core and keeps no CoreWaits")
