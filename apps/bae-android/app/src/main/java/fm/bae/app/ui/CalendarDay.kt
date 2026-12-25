package fm.bae.app.ui

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import java.time.Instant
import java.time.LocalDate
import java.time.ZoneId

/** The day the viewer's calendar shows, and the viewer's time zone. */
data class CalendarDay(
    val date: LocalDate,
    val zone: ZoneId,
)

/**
 * The viewer's calendar day at the moment [LocalNowMs] gives, read again when the system says that the date, the time
 * or the time zone changed. Android delivers what it says while the app is cached once the app is active again.
 */
@Composable
fun rememberCalendarDay(): State<CalendarDay> {
    val context = LocalContext.current
    val nowMs = LocalNowMs.current
    val day = remember(nowMs) { mutableStateOf(calendarDay(nowMs())) }
    DisposableEffect(context, day) {
        fun read() {
            day.value = calendarDay(nowMs())
        }
        val receiver =
            object : BroadcastReceiver() {
                override fun onReceive(
                    context: Context,
                    intent: Intent,
                ) = read()
            }
        val changes =
            IntentFilter().apply {
                addAction(Intent.ACTION_DATE_CHANGED)
                addAction(Intent.ACTION_TIME_CHANGED)
                addAction(Intent.ACTION_TIMEZONE_CHANGED)
            }
        // Only Android can send these protected broadcasts, so the registration takes no exported flag.
        context.registerReceiver(receiver, changes)
        // No broadcast reaches the receiver for a change between the first read and the registration.
        read()
        onDispose { context.unregisterReceiver(receiver) }
    }
    return day
}

private fun calendarDay(nowMs: Long): CalendarDay {
    val zone = ZoneId.systemDefault()
    return CalendarDay(Instant.ofEpochMilli(nowMs).atZone(zone).toLocalDate(), zone)
}
