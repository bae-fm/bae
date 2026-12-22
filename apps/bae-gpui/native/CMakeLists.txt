cmake_minimum_required(VERSION 3.20)
project(bae_crash_capture LANGUAGES C CXX)

set(CMAKE_POSITION_INDEPENDENT_CODE ON)
set(SENTRY_BACKEND crashpad CACHE STRING "")
set(SENTRY_BUILD_SHARED_LIBS OFF CACHE BOOL "")
set(SENTRY_BUILD_TESTS OFF CACHE BOOL "")
set(SENTRY_BUILD_EXAMPLES OFF CACHE BOOL "")
set(SENTRY_ENABLE_INSTALL OFF CACHE BOOL "")
set(CRASHPAD_ZLIB_SYSTEM OFF CACHE BOOL "")
set(SENTRY_BUILD_RUNTIMESTATIC ON CACHE BOOL "")
if(CMAKE_SYSTEM_NAME STREQUAL "Linux")
    # Both transports use dlopen. Their build needs libcurl's headers.
    add_library(CURL::libcurl INTERFACE IMPORTED)
    target_include_directories(CURL::libcurl INTERFACE "${CURL_HEADERS}")
    set(SENTRY_LINK_CURL OFF CACHE STRING "")
endif()
add_subdirectory("${SENTRY_SOURCE}" sentry)
add_library(bae_crash_capture SHARED sentry.c)
target_link_libraries(bae_crash_capture PRIVATE sentry)
set_property(TARGET bae_crash_capture PROPERTY MSVC_RUNTIME_LIBRARY "MultiThreaded")

set_target_properties(bae_crash_capture crashpad_handler PROPERTIES
    RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/runtime"
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}/runtime"
    RUNTIME_OUTPUT_DIRECTORY_RELEASE "${CMAKE_BINARY_DIR}/runtime"
    LIBRARY_OUTPUT_DIRECTORY_RELEASE "${CMAKE_BINARY_DIR}/runtime"
)
