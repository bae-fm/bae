package fm.bae.app.data

import kotlinx.coroutines.MainScope

/** A list whose reads never start, for a test that says itself how far the kept row moved. */
internal fun unreadList(): OpenList<*> =
    OpenList(
        MainScope(),
        ListReads<Nothing>(view = { _, _ -> error("not read") }, count = { error("not read") }),
        onChange = {},
        onFailure = {},
    )
