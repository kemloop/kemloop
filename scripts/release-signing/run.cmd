@echo off
rem Starts ReleaseSigning.java with Java 25 and Google's apksig library (README.md).
setlocal
cd /d "%~dp0"

set "JAVA="
for /d %%d in ("%ProgramFiles%\Microsoft\jdk-25*") do set "JAVA=%%d\bin\java.exe"
if not defined JAVA (
  echo Installing Java 25, from Microsoft...
  winget install --id Microsoft.OpenJDK.25 --exact --source winget --accept-source-agreements --accept-package-agreements
  for /d %%d in ("%ProgramFiles%\Microsoft\jdk-25*") do set "JAVA=%%d\bin\java.exe"
)
if not defined JAVA (
  echo Java 25 could not be installed. Get it from https://learn.microsoft.com/java/openjdk/download
  exit /b 1
)

for /f "tokens=1,2" %%a in (apksig.txt) do (
  set "URL=%%a"
  set "SHA256=%%b"
)
if not exist apksig.jar curl.exe -fsSL -o apksig.jar "%URL%"
if not exist apksig.jar (
  echo apksig could not be downloaded. Check the internet connection.
  exit /b 1
)
rem Checked every time: it handles the keys.
powershell -NoProfile -Command "if ((Get-FileHash apksig.jar -Algorithm SHA256).Hash -ne $env:SHA256) { exit 1 }"
if errorlevel 1 (
  echo apksig.jar is not the expected file. Delete it and try again.
  exit /b 1
)

"%JAVA%" -cp apksig.jar ReleaseSigning.java %*
