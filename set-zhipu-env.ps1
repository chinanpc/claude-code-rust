param(
    [string]$ApiKey,
    [string]$Model,
    [string]$BaseUrl = "https://open.bigmodel.cn/api/anthropic",
    [switch]$NoPause
)

$ErrorActionPreference = "Stop"
[Console]::InputEncoding = [System.Text.UTF8Encoding]::new()
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new()
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$settingsPath = Join-Path $root ".claude\settings.local.json"

function Read-UserEnv([string]$Name) {
    [System.Environment]::GetEnvironmentVariable($Name, "User")
}

$savedApiKey = Read-UserEnv "ZHIPU_API_KEY"
$savedBaseUrl = Read-UserEnv "ZHIPU_BASE_URL"
if ([string]::IsNullOrWhiteSpace($savedBaseUrl)) {
    $savedBaseUrl = $BaseUrl
}

if (-not $Model -and (Test-Path $settingsPath)) {
    try {
        $json = Get-Content $settingsPath -Raw | ConvertFrom-Json
        if ($json.model) {
            $Model = [string]$json.model
        }
    } catch {
    }
}

if (-not $ApiKey) {
    Write-Host ""
    Write-Host "配置 Claw Code 的智普设置" -ForegroundColor Cyan
    Write-Host "密钥：直接按 Enter 表示保留当前值。" -ForegroundColor DarkGray
    Write-Host "默认模型：直接按 Enter 表示使用 glm-4.7 或保留当前值。" -ForegroundColor DarkGray
    Write-Host "接口地址：直接按 Enter 表示使用默认兼容地址。" -ForegroundColor DarkGray
    Write-Host ""

    if ($savedApiKey) {
        $masked = if ($savedApiKey.Length -le 8) { "********" } else { $savedApiKey.Substring(0, 4) + "..." + $savedApiKey.Substring($savedApiKey.Length - 4) }
        $inputApiKey = Read-Host "智普 API Key [$masked]"
        if ([string]::IsNullOrWhiteSpace($inputApiKey)) {
            $ApiKey = $savedApiKey
        } else {
            $ApiKey = $inputApiKey.Trim()
        }
    } else {
        $ApiKey = (Read-Host "智普 API Key").Trim()
    }
}

if (-not $Model) {
    $Model = "glm-4.7"
}

if ($savedBaseUrl -and $BaseUrl -eq "https://open.bigmodel.cn/api/anthropic") {
    $BaseUrl = $savedBaseUrl
}

if (-not $PSBoundParameters.ContainsKey("Model")) {
    $inputModel = Read-Host "默认模型 [$Model]"
    if (-not [string]::IsNullOrWhiteSpace($inputModel)) {
        $Model = $inputModel.Trim()
    }
}

if (-not $PSBoundParameters.ContainsKey("BaseUrl")) {
    $inputBaseUrl = Read-Host "接口地址 [$BaseUrl]"
    if (-not [string]::IsNullOrWhiteSpace($inputBaseUrl)) {
        $BaseUrl = $inputBaseUrl.Trim()
    }
}

if ([string]::IsNullOrWhiteSpace($ApiKey)) {
    throw "API Key 不能为空。"
}

[System.Environment]::SetEnvironmentVariable("ZHIPU_API_KEY", $ApiKey, "User")
[System.Environment]::SetEnvironmentVariable("ZHIPU_BASE_URL", $BaseUrl, "User")
[System.Environment]::SetEnvironmentVariable("ZHIPU_API_KEY", $ApiKey, "Process")
[System.Environment]::SetEnvironmentVariable("ZHIPU_BASE_URL", $BaseUrl, "Process")

$settingsDir = Split-Path -Parent $settingsPath
if (-not (Test-Path $settingsDir)) {
    New-Item -ItemType Directory -Path $settingsDir | Out-Null
}

$settings = @{
    model = $Model
} | ConvertTo-Json

$utf8NoBom = New-Object System.Text.UTF8Encoding($false)
[System.IO.File]::WriteAllText($settingsPath, $settings, $utf8NoBom)

Write-Host ""
Write-Host "智普配置已保存。" -ForegroundColor Green
Write-Host "用户环境变量: ZHIPU_API_KEY, ZHIPU_BASE_URL"
Write-Host "默认模型: $Model"
Write-Host "配置文件: $settingsPath"
Write-Host ""
Write-Host "提示："
Write-Host "  启动 CLI: .\start-claw.bat"
Write-Host "  会话中切换模型: /model glm-5"
Write-Host "  以后修改密钥: .\set-zhipu-env.ps1"

if (-not $NoPause) {
    Write-Host ""
    Read-Host "按 Enter 关闭"
}
