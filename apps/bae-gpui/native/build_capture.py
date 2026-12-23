"""Build the crash reporter and its matching handler for the Bazel target."""

import os
import pathlib
import platform
import shutil
import subprocess
import sys
import tempfile


def main():
    wrapper, sdk, destination, target_os, *tools = sys.argv[1:]
    output = pathlib.Path(destination).absolute()
    with tempfile.TemporaryDirectory(dir=pathlib.Path.cwd()) as build:
        if target_os == "windows":
            (target_cpu,) = tools
            cmake = "cmake"
            # vcvarsall selects the compiler. Use it directly, without
            # asking MSBuild to discover a Visual Studio toolset again.
            if os.environ["VSCMD_ARG_TGT_ARCH"].lower() != target_cpu.lower():
                sys.exit(f"Visual Studio did not select the {target_cpu} compiler")
            generator = [
                "-G", "NMake Makefiles",
                "-DCMAKE_C_COMPILER=cl.exe", "-DCMAKE_CXX_COMPILER=cl.exe",
            ]
            names = ("bae_crash_capture.dll", "crashpad_handler.exe")
        else:
            target_cpu, *paths = tools
            sysroot, cmake, clang, curl_header, ninja = map(
                lambda path: pathlib.Path(path).absolute(), paths
            )
            if platform.machine() != "x86_64":
                sys.exit("The Linux crash reporter needs an x86_64 build worker")
            generator = [
                "-G", "Ninja", f"-DCMAKE_MAKE_PROGRAM={ninja}",
                f"-DCMAKE_C_COMPILER={clang}",
                f"-DCMAKE_CXX_COMPILER={clang.with_name('clang++')}",
                f"-DCMAKE_ASM_COMPILER={clang}",
                f"-DCMAKE_AR={clang.with_name('llvm-ar')}",
                f"-DCMAKE_RANLIB={clang.with_name('llvm-ranlib')}",
                f"-DCMAKE_SYSROOT={sysroot}",
                f"-DCURL_HEADERS={curl_header.parents[1]}",
                "-DCMAKE_EXE_LINKER_FLAGS=-fuse-ld=lld",
                "-DCMAKE_SHARED_LINKER_FLAGS=-fuse-ld=lld",
            ]
            if target_cpu != "x86_64":
                triple = f"{target_cpu}-linux-gnu"
                generator += [
                    "-DCMAKE_SYSTEM_NAME=Linux",
                    f"-DCMAKE_SYSTEM_PROCESSOR={target_cpu}",
                    f"-DCMAKE_C_COMPILER_TARGET={triple}",
                    f"-DCMAKE_CXX_COMPILER_TARGET={triple}",
                    f"-DCMAKE_ASM_COMPILER_TARGET={triple}",
                ]
            names = ("libbae_crash_capture.so", "crashpad_handler")
        subprocess.run(
            [
                cmake, "-S", str(pathlib.Path(wrapper).absolute().parent),
                "-B", build, *generator, "-DCMAKE_BUILD_TYPE=Release",
                f"-DSENTRY_SOURCE={pathlib.Path(sdk).absolute().parent}",
            ],
            check=True,
        )
        subprocess.run(
            [cmake, "--build", build, "--config", "Release", "--parallel", "1",
             "--target", "bae_crash_capture", "crashpad_handler"],
            check=True,
        )
        output.mkdir(parents=True, exist_ok=True)
        for name in names:
            shutil.copy2(pathlib.Path(build) / "runtime" / name, output / name)


if __name__ == "__main__":
    main()
