"""swift_library, with the cores its compile can use.

swiftc emits a module in one job and compiles its files in up to one job for
each file, one job at a time unless `-j` says otherwise. Each compile asks
NativeLink for as many cores as it has jobs, up to _CORES, and passes swiftc the
same number. A rules_swift patch gives the compile the exec group
`swift_compile`, so the archive step asks for no more than it did.
"""

load("@rules_swift//swift:swift.bzl", "swift_library")

# The most cores one compile asks for and runs jobs on. Builds lets an action
# ask for 4 (`builds help`, NATIVELINK), but the Macs' action logs of December
# 18-19, 2026 show that 14,364 compiles at -j4 used 2.1 cores at the median, 2.8
# at the 90th percentile and 3.1 at the 99th (CPU time over wall time), so a
# fourth core sat reserved and idle.
_CORES = 3

# A source_count for srcs with at least this many files, past which the count
# changes nothing.
SEVERAL_FILES = _CORES - 1

def parallel_swift_library(name, srcs, copts, source_count = None, **kwargs):
    """A swift_library whose compile runs its jobs on several cores.

    Args:
        name: the target's name.
        srcs: the module's Swift files.
        copts: the compile's other flags.
        source_count: how many Swift files `srcs` stands for, when it has
            fewer than SEVERAL_FILES entries and one of them is not a Swift
            file, such as a filegroup or a select().
        **kwargs: swift_library's other attributes.
    """
    if source_count == None:
        # Each entry of a list stands for at least one file.
        if type(srcs) != "list" or (len(srcs) < SEVERAL_FILES and [src for src in srcs if not src.endswith(".swift")]):
            fail("%s: give source_count, since srcs does not say how many Swift files it has" % name)
        source_count = len(srcs)

    # One job emits the module, beside the jobs that compile the files.
    cores = min(_CORES, source_count + 1)
    swift_library(
        name = name,
        srcs = srcs,
        copts = copts + ["-j%d" % cores],
        exec_properties = {"swift_compile.cpu_count": str(cores)},
        **kwargs
    )
