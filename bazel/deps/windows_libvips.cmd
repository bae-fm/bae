@echo off
setlocal
set "arch=x64"
if "%1"=="aarch64" set "arch=arm64"
call "%BAZEL_VC%\Auxiliary\Build\vcvarsall.bat" %arch%
if errorlevel 1 exit /b 1
"%BAZEL_SH%" bazel/deps/windows_libvips.sh %*
if not "%errorlevel%"=="0" exit /b %errorlevel%
rem Git's bash is an x64 program, which Windows on ARM emulates, and it can end
rem early with status 0. cmd looks for the file that the script copies last.
set "dist=%~3"
if not exist "%dist:/=\%\VERSION" (
    echo %~nx0: bazel/deps/windows_libvips.sh ended with status 0 and left no whole dist in %3 1>&2
    exit /b 1
)
