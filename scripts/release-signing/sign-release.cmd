@echo off
rem Double-click to sign the build in the downloads folder (README.md).
call "%~dp0run.cmd" sign %*
if not defined CI pause
