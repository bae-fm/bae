package fm.bae.app.ui.work

/** An interaction with the queue's sheet, performed and checked as an [Interaction] is. */
enum class QueueInteraction : BudgetedInteraction {
    /** A tap on Queue in the bar opens the queue. */
    OPEN_QUEUE,

    /** A tap on a queued track plays it and closes the queue. */
    SKIP_TO_QUEUE_ENTRY,

    /** Remove from queue in a queued track's menu takes the track out of the queue. */
    REMOVE_FROM_QUEUE,

    /** A held queue row moves where the finger drags it. */
    DRAG_QUEUE_ENTRY,

    /** A held queue row let go with no drag, after a sync added tracks above, leaves the playing track on top. */
    LET_GO_OF_A_LIFTED_QUEUE_TRACK,

    /** A queue row that a finger touched before a sync added tracks above is the row a later drag moves. */
    DRAG_A_QUEUE_TRACK_TOUCHED_BEFORE_A_SYNC,

    /** A sync adds tracks above the upcoming tracks on screen, and the queue keeps its top track where it is. */
    SYNC_ROWS_ABOVE_THE_QUEUE,

    /** A scroll of the queue while a finger holds a row lifted, past which a sync added tracks, stays once it lifts. */
    SCROLL_THE_QUEUE_DURING_A_DRAG,

    /** A queue track dropped at the top of a scrolled queue shows there. */
    DROP_A_QUEUE_TRACK_AT_THE_TOP,

    /** A queue track dropped at the top where the move fails goes back, and the rows the drop left stay. */
    DROP_A_QUEUE_TRACK_THAT_FAILS_TO_MOVE,

    /** The queue's top track dragged down leaves the rows where the drop left them. */
    DRAG_THE_TOP_QUEUE_TRACK_DOWN,

    /** A queue track dragged while a sync adds tracks above leaves the rows where the drop left them. */
    DRAG_A_QUEUE_TRACK_AS_TRACKS_COME_ABOVE,

    /** A scroll up by a row while a queue move is out stays when the move returns. */
    SCROLL_UP_A_ROW_DURING_A_QUEUE_MOVE,

    /** A scroll down past the moved track's old place while a queue move is out stays when the move returns. */
    SCROLL_DOWN_DURING_A_QUEUE_MOVE,

    /** A scroll up past the tracks the queue has read while a queue move is out stays when the move returns. */
    SCROLL_PAST_A_SCREEN_DURING_A_QUEUE_MOVE,
}
