package fm.bae.app.ui.work

/** Why a composable that emits no node in an interaction may run as often as its table says. */
internal const val EMITS_NO_NODE = "emits no node that laid out in this interaction; the count measured as it ran"

/** Why a count is over the default when no reason for it is known. */
internal const val MEASURED = "the count measured as the interaction ran; no reason for work over the default is known"

/** Why a composable that returns something to its caller may run as often as its table says. */
internal const val VALUE_OR_MODIFIER = "returns a value or a modifier and emits no node; it runs with each run of its caller"

/** Why a composable with no root node of its own that counts layout may run as often as its table says. */
internal const val INSIDE_CALLER = "has no root node that counts layout in this interaction; no reason for work over the default is known"

/** Why a person's page may run more often than the default. */
internal const val RUNS_FOR_EACH_PERSON_READ =
    "the page reads its sections, its text and each section's rows itself, so it runs again for each answer"

/** Why a page that reads several answers itself may run more often than the default. */
internal const val RUNS_FOR_EACH_ANSWER = "the page reads the answers of its reads itself, so it runs again for each answer"
