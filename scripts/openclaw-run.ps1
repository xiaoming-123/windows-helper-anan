param(
  [Parameter(Mandatory = $true, ValueFromRemainingArguments = $true)]
  [string[]]$Command
)

$ErrorActionPreference = "Stop"
. (Join-Path $PSScriptRoot "openclaw-env.ps1")

if ($Command.Count -eq 0) {
  Write-Error "Usage: openclaw-run.ps1 <openclaw subcommand...>"
}

& openclaw @Command
exit $LASTEXITCODE
