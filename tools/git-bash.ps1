# Runs a bash script with Git for Windows' bash.
#
# A bare `bash` on a Windows PATH can resolve to the WSL launcher in WindowsApps, which
# runs the script as Linux, without the Windows toolchain or the host's gh login. Git
# Bash ships with git, so it is found from git's own install rather than from PATH.
param(
    [Parameter(Mandatory)][string]$Script,
    [Parameter(ValueFromRemainingArguments)][string[]]$Arguments = @()
)

$ErrorActionPreference = 'Stop'

$execPath = git --exec-path
if ($LASTEXITCODE -ne 0 -or -not $execPath) {
    throw 'git is required to locate Git Bash'
}
# git --exec-path is <git root>/<mingw64|ucrt64|...>/libexec/git-core.
$bash = Join-Path $execPath '..\..\..\bin\bash.exe'
if (-not (Test-Path -LiteralPath $bash -PathType Leaf)) {
    throw "Git Bash was not found at $bash"
}

& (Resolve-Path -LiteralPath $bash).Path $Script @Arguments
exit $LASTEXITCODE
