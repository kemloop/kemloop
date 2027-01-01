@echo off
rem Double-click, once, to make the keys that sign the releases (README.md).
call "%~dp0run.cmd" create-keys
if not defined CI pause
