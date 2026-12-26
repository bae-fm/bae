package fm.bae.app.session

import android.content.Context
import android.system.ErrnoException
import fm.bae.app.BaeLogger
import fm.bae.app.BuildConfig
import fm.bae.app.configuredBuildString
import io.sentry.Sentry
import io.sentry.SentryEvent
import io.sentry.SentryLevel
import io.sentry.SentryOptions
import io.sentry.android.core.SentryAndroid
import io.sentry.android.core.SentryAndroidOptions

private const val CRASH_REPORTING_TAG = "bae.CrashReporting"
private val crashReportingLogger = BaeLogger(CRASH_REPORTING_TAG)

object BaeCrashReporting {
    fun configure(context: Context) {
        // The baeium edition ships without crash reporting by design, so its
        // absence is expected and silent.
        if (BuildConfig.BAE_EDITION != "bae") return

        val dsn = configuredBuildString(BuildConfig.BAE_SENTRY_DSN)
        val environment = configuredBuildString(BuildConfig.BAE_ENVIRONMENT)
        val gitCommit = configuredBuildString(BuildConfig.BAE_GIT_COMMIT)
        if (dsn == null || environment == null || gitCommit == null) {
            crashReportingLogger.warning(
                "Crash reporting disabled: Sentry not configured at build time " +
                    "(need BAE_SENTRY_DSN, BAE_ENVIRONMENT, BAE_GIT_COMMIT). " +
                    "Crashes will not be reported.",
            )
            return
        }

        try {
            SentryAndroid.init(context) { options -> setOptions(options, dsn, environment, gitCommit) }
            Sentry.configureScope { scope ->
                scope.setTag("edition", BuildConfig.BAE_EDITION)
                scope.setTag("git_commit", gitCommit)
            }
        } catch (e: Exception) {
            crashReportingLogger.error("Failed to configure crash reporting", e)
        }
    }

    /** Sets on [options] what bae's crash reporting starts with. */
    fun setOptions(
        options: SentryAndroidOptions,
        dsn: String,
        environment: String,
        gitCommit: String,
    ) {
        options.dsn = dsn
        options.environment = environment
        options.release = "bae@${BuildConfig.VERSION_NAME}+$gitCommit"
        options.dist = gitCommit
        options.isSendDefaultPii = false
        options.isEnableNdk = true
        options.beforeSend = SentryOptions.BeforeSendCallback { event, _ -> withoutCrashText(event) }
    }

    /**
     * Takes the text out of a crash's [event], since an exception's message can contain a path, a tag
     * value or a credential. A fatal event is a crash, whose exceptions the SDK fills from what was
     * thrown. An event of another level stays as the code that reports it built it.
     */
    private fun withoutCrashText(event: SentryEvent): SentryEvent {
        if (event.level != SentryLevel.FATAL) return event
        event.exceptions?.forEach { it.value = null }
        systemError(event.throwable)?.let { event.contexts.put("error", mapOf("system_error" to it)) }
        return event
    }

    /** The system error number of [thrown], or of the first of its causes that has one. */
    private fun systemError(thrown: Throwable?): Int? {
        // A chain of causes can loop.
        val seen = mutableSetOf<Throwable>()
        return generateSequence(thrown) { it.cause }
            .takeWhile(seen::add)
            .filterIsInstance<ErrnoException>()
            .firstOrNull()
            ?.errno
    }
}
