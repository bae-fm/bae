# shellcheck shell=sh
# Adds each name of --test_filter's comma list to the arguments of the script
# that sources this file: NAME, or --skip=NAME for -NAME. libtest reads no
# TESTBRIDGE_TEST_ONLY, and baezel passes the names to the program of a
# rust_test alone, so a script that runs a libtest program passes them itself.
# The script runs with `set -f`, so that no name expands to file names.
IFS=,
for name in ${TESTBRIDGE_TEST_ONLY:-}; do
    case $name in
    -) ;;
    -*) set -- "$@" "--skip=${name#-}" ;;
    ?*) set -- "$@" "$name" ;;
    esac
done
unset IFS
