@echo off
setlocal
set "arch=x64"
if "%1"=="aarch64" set "arch=arm64"
call "%BAZEL_VC%\Auxiliary\Build\vcvarsall.bat" %arch%
if errorlevel 1 exit /b 1
"%BAZEL_SH%" bazel/deps/windows_libvips.sh %*
exit /b %errorlevel%
