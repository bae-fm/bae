"""The link of an app that test bundles load into."""

# A test bundle links against the app that hosts it (`-bundle_loader`) and takes
# the app's code from there, so a host keeps its global symbols
# (-export_dynamic), which an executable's dead strip would otherwise drop when
# the app itself does not reach them. No bundle calls the host's Rust, so the
# host exports none of it and dead strips what the app cannot reach: the names
# of Rust's v0 mangling, and of the legacy mangling of the standard library that
# rustc ships. An unexported function keeps its name in the symbol table, which
# a panic's backtrace reads.
#
# The Apple toolchain passes each of these linkopts to the linker (-Wl).
TEST_HOST_LINKOPTS = [
    "-export_dynamic",
    "-unexported_symbol,__R*",
    "-unexported_symbol,__ZN*17h*E",
]
