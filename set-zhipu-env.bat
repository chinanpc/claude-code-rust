@echo off
chcp 65001 >nul
set SCRIPT_DIR=%~dp0
powershell -NoExit -NoProfile -ExecutionPolicy Bypass -Command "[Console]::InputEncoding=[System.Text.UTF8Encoding]::new(); [Console]::OutputEncoding=[System.Text.UTF8Encoding]::new(); & '%SCRIPT_DIR%set-zhipu-env.ps1'"
