"""swift_library, with jobs and slots for its compile.

swiftc emits a module in one job and compiles its files in up to one job for
each file, one job at a time unless `-j` says otherwise. Each compile passes
swiftc as many jobs as that gives it, up to _JOBS, and asks NativeLink for as
many slots as jobs, up to _SLOTS. A slot stands for a core that the compile
computes on, and jobs don't keep a core each busy, so _SLOTS is less than _JOBS.
A rules_swift patch gives the compile the exec group `swift_compile`, so the
archive step asks for no more than it did.
"""

load("@rules_swift//swift:swift.bzl", "swift_library")

# The most jobs one compile runs, and the most slots it asks for. A worker holds
# swiftc to neither (`builds help`, NATIVELINK). The Macs' action logs of
# December 24, 2026, 08:00 to 14:17, show that 8,522 compiles at -j3 used 1.8
# cores at the median, 2.2 at the 90th percentile and 2.5 at the 99th (CPU time
# over wall time), and that their summed CPU time was under 2 seconds for each
# second they ran, so a compile asks for 2 slots. On the Mac with 6,497 of
# them, the compiles that used more than 2 cores made up a third of the wall
# time, so a compile keeps a third job.
_JOBS = 3
_SLOTS = 2

# A source_count for srcs with at least this many files, past which the count
# changes nothing.
SEVERAL_FILES = _JOBS - 1

def parallel_swift_library(name, srcs, copts, source_count = None, **kwargs):
    """A swift_library whose compile runs several jobs.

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
    jobs = min(_JOBS, source_count + 1)
    swift_library(
        name = name,
        srcs = srcs,
        # One package for bae's modules: the repo generates BaeBridge and builds
        # the modules that add conformances to its types.
        package_name = "bae",
        copts = copts + ["-j%d" % jobs],
        exec_properties = {"swift_compile.cpu_count": str(min(_SLOTS, jobs))},
        **kwargs
    )
