$ErrorActionPreference = "Stop"
[Console]::InputEncoding = [System.Text.UTF8Encoding]::new()
[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new()
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
Set-Location $root

function Read-UserEnv([string]$Name) {
    [System.Environment]::GetEnvironmentVariable($Name, "User")
}

function Start-Claw {
    $apiKey = Read-UserEnv "ZHIPU_API_KEY"
    $baseUrl = Read-UserEnv "ZHIPU_BASE_URL"

    if ([string]::IsNullOrWhiteSpace($apiKey)) {
        Write-Host ""
        Write-Host "尚未配置 ZHIPU_API_KEY，请先选择 2 进行配置。" -ForegroundColor Yellow
        Write-Host ""
        Pause
        return
    }

    if ([string]::IsNullOrWhiteSpace($baseUrl)) {
        $baseUrl = "https://open.bigmodel.cn/api/anthropic"
    }

    $env:ZHIPU_API_KEY = $apiKey
    $env:ZHIPU_BASE_URL = $baseUrl

    $localExe = Join-Path $root "claw.exe"
    $releaseExe = Join-Path $root "target\release\claw.exe"
    $debugExe = Join-Path $root "target\debug\claw.exe"

    if (Test-Path $localExe) {
        & $localExe
        return
    }

    if (Test-Path $releaseExe) {
        & $releaseExe
        return
    }

    if (Test-Path $debugExe) {
        & $debugExe
        return
    }

    Write-Host ""
    Write-Host "未找到可执行文件，正在尝试构建 debug 版本..." -ForegroundColor Cyan
    cargo build
    if ($LASTEXITCODE -ne 0) {
        Write-Host ""
        Write-Host "构建失败。" -ForegroundColor Red
        Write-Host ""
        Pause
        return
    }

    if (Test-Path $debugExe) {
        & $debugExe
        return
    }

    Write-Host ""
    Write-Host "构建完成，但仍未找到 claw.exe。" -ForegroundColor Red
    Write-Host ""
    Pause
}

while ($true) {
    Clear-Host
    $currentModel = "glm-4.7"
    $settingsPath = Join-Path $root ".claude\settings.local.json"
    if (Test-Path $settingsPath) {
        try {
            $json = Get-Content $settingsPath -Raw | ConvertFrom-Json
            if ($json.model) {
                $currentModel = [string]$json.model
            }
        } catch {
        }
    }

    Write-Host "==============================" -ForegroundColor DarkCyan
    Write-Host "       Claw Code 启动器" -ForegroundColor Cyan
    Write-Host "==============================" -ForegroundColor DarkCyan
    Write-Host "       作者: Mr.NPC" -ForegroundColor DarkGray
    Write-Host "       版本: v0.3" -ForegroundColor DarkGray
    Write-Host ""
    Write-Host "当前默认模型: $currentModel"
    Write-Host ""
    Write-Host "1. 启动 CLI"
    Write-Host "2. 修改密钥 / 默认模型"
    Write-Host "3. 退出"
    Write-Host ""

    $choice = Read-Host "请选择操作 [1-3]"

    switch ($choice.Trim()) {
        "1" {
            Start-Claw
            Write-Host ""
            Read-Host "claw 已退出，按 Enter 返回菜单"
        }
        "2" {
            & (Join-Path $root "set-zhipu-env.ps1") -NoPause
            Write-Host ""
            Read-Host "配置完成，按 Enter 返回菜单"
        }
        "3" {
            break
        }
        default {
            Write-Host ""
            Write-Host "输入无效，请重新选择。" -ForegroundColor Yellow
            Start-Sleep -Milliseconds 900
        }
    }
}
