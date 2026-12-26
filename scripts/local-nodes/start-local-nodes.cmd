@echo off
rem Double-click to start the local Kemloop nodes (docs/local-test.md).
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0local-nodes.ps1" %*
pause
