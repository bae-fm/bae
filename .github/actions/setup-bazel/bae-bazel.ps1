# Keep execroot paths short on the runner's work drive. The standalone rc
# excludes the workspace's remote execution and cache settings.
$drive = Split-Path -Qualifier $env:RUNNER_TEMP
& "$PSScriptRoot\bazelisk.exe" "--output_user_root=$drive/b" "--output_base=$drive/o" `
    --windows_enable_symlinks --noworkspace_rc "--bazelrc=$env:GITHUB_WORKSPACE/bazel/standalone.bazelrc" @args
exit $LASTEXITCODE
