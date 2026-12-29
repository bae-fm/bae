#include <sentry.h>
#include <stdint.h>

#ifdef _WIN32
#define BAE_EXPORT __declspec(dllexport)
typedef wchar_t bae_path_char;
#else
#define BAE_EXPORT __attribute__((visibility("default")))
typedef char bae_path_char;
#endif

static void configure_scope(sentry_scope_t *scope, void *commit) {
    sentry_scope_set_user(scope, sentry_value_new_null());
    sentry_scope_set_tag(scope, "edition", "bae");
    sentry_scope_set_tag(scope, "git_commit", commit);
}

BAE_EXPORT int bae_crash_init(const char *dsn, const char *release,
    const char *dist, const char *commit, const bae_path_char *database,
    const bae_path_char *handler, uint64_t timeout_ms) {
    sentry_options_t *options = sentry_options_new();
    if (!options) {
        return 1;
    }
    sentry_options_set_dsn(options, dsn);
    sentry_options_set_environment(options, "production");
    sentry_options_set_release(options, release);
    sentry_options_set_dist(options, dist);
    sentry_options_set_debug(options, 0);
    sentry_options_set_initial_scope(options, configure_scope, (void *)commit);
    sentry_options_set_auto_session_tracking(options, 0);
    sentry_options_set_send_client_reports(options, 0);
    sentry_options_set_max_breadcrumbs(options, 0);
    sentry_options_set_attach_screenshot(options, 0);
    sentry_options_set_attach_stacktrace(options, 0);
    sentry_options_set_shutdown_timeout(options, timeout_ms);
#ifdef _WIN32
    sentry_options_set_database_pathw(options, database);
    sentry_options_set_handler_pathw(options, handler);
    sentry_options_set_crashpad_limit_stack_capture_to_sp(options, 1);
#else
    sentry_options_set_database_path(options, database);
    sentry_options_set_handler_path(options, handler);
    sentry_options_set_max_stack_capture_size(options, 64 * 1024);
#endif
    if (sentry_init(options) != 0) {
        return 2;
    }
    return 0;
}

BAE_EXPORT int bae_crash_event(const char *operation, const char *detail,
    const char *const *names, const char *const *values, size_t field_count,
    const uintptr_t *addresses, size_t count) {
    sentry_value_t event = sentry_value_new_message_event(
        SENTRY_LEVEL_ERROR, "bae", operation);
    sentry_value_t context = sentry_value_new_object();
    sentry_value_set_by_key(context, "operation", sentry_value_new_string(operation));
    sentry_value_set_by_key(context, "detail", sentry_value_new_string(detail));
    sentry_value_t contexts = sentry_value_new_object();
    sentry_value_set_by_key(contexts, "bug", context);
    // The fields that say what kind of failure it was, when the bug has any.
    if (field_count > 0) {
        sentry_value_t error = sentry_value_new_object();
        for (size_t i = 0; i < field_count; i++) {
            sentry_value_set_by_key(error, names[i], sentry_value_new_string(values[i]));
        }
        sentry_value_set_by_key(contexts, "error", error);
    }
    sentry_value_set_by_key(event, "contexts", contexts);
    // Sentry resolves the addresses with the release's symbols, by the modules
    // that the SDK lists in the event.
    sentry_value_t thread = sentry_value_new_object();
    sentry_value_set_stacktrace(thread, (void **)addresses, count);
    sentry_event_add_thread(event, thread);
    sentry_uuid_t id = sentry_capture_event(event);
    return sentry_uuid_is_nil(&id);
}

BAE_EXPORT int bae_crash_close(uint64_t timeout_ms) {
    int timed_out = sentry_flush(timeout_ms);
    int undelivered = sentry_close();
    return timed_out || undelivered;
}
