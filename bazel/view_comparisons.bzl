"""The environment of a test app whose tests count SwiftUI's work."""

# AttributeGraph builds each type's comparison layout on a background thread,
# and until a view type's layout is ready, SwiftUI finds a view of that type
# changed and runs its body again, even when its values are equal. The tests
# count those runs (ViewWorkCounter), so the first cases of a launch would
# count work that its later cases don't, in amounts that depend on that
# thread's timing. With the layouts built on first use, a case counts the same
# work wherever it runs in its launch. Test apps only: the app people run
# never sets the variable.
EXACT_VIEW_COMPARISONS = {"AG_ASYNC_LAYOUTS": "0"}
