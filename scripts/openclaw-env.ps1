# OpenClaw 项目内运行环境（与 windows-helper 共用局域网 LLM）
$ProjectRoot = Split-Path -Parent $PSScriptRoot
$OpenClawDir = Join-Path $ProjectRoot "openclaw"

$env:OPENCLAW_STATE_DIR = Join-Path $OpenClawDir "state"
$env:OPENCLAW_CONFIG_PATH = Join-Path $OpenClawDir "openclaw.json"

$dotenv = Join-Path $OpenClawDir ".env"
if (Test-Path $dotenv) {
  Get-Content $dotenv | ForEach-Object {
    if ($_ -match '^\s*([^#=]+)=(.*)$') {
      $name = $matches[1].Trim()
      $value = $matches[2].Trim().Trim('"')
      Set-Item -Path "env:$name" -Value $value
    }
  }
}

if (-not $env:LOCAL_LLM_API_KEY) { $env:LOCAL_LLM_API_KEY = "123456" }

$Bin = Join-Path $ProjectRoot "node_modules\.bin"
if (Test-Path $Bin) { $env:Path = "$Bin;$env:Path" }

Write-Host "OpenClaw STATE: $env:OPENCLAW_STATE_DIR"
Write-Host "OpenClaw CONFIG: $env:OPENCLAW_CONFIG_PATH"
