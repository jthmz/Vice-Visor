@echo off
setlocal DisableDelayedExpansion
title Vice Visor - Offline story setup
set "result=1"
set "mode="
if "%~1"=="" goto build
if /i "%~1"=="--check" set "mode=--check"
if /i "%~1"=="--console" goto build
if /i "%~1"=="--build-check" goto build
if not defined mode exit /b 2

:build
echo VICE VISOR   /   Offline story setup
set "compiler=%SystemRoot%\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
if not exist "%compiler%" goto unsupported
if not defined TEMP goto finish
set "src=%~dp0launcher\desktop"
set "key=%~dp0launcher\ReleaseKey.xml"
set "stage=%TEMP%\ViceVisor-Setup-%RANDOM%-%RANDOM%-%RANDOM%"
mkdir "%stage%" || goto finish
set "launcher=%stage%\ViceVisor-Launch.exe"
set "manager=%stage%\ViceVisor-Mods.exe"
set "setup=%stage%\ViceVisor-Setup.exe"
"%compiler%" /nologo /target:winexe /optimize+ /langversion:5 /utf8output /codepage:65001 /r:System.Web.Extensions.dll /r:System.Windows.Forms.dll /r:System.Net.Http.dll /r:System.Drawing.dll /r:System.IO.Compression.dll /resource:"%key%",ReleaseKey.xml /resource:"%~dp0crates\larp-gpu\src\overlay\visor\mascot.rgba",mascot.rgba /win32icon:"%src%\ViceVisor-Sunset.ico" /out:"%launcher%" "%src%\ViceVisor.cs" "%src%\Updates.cs" "%src%\Home.cs" "%src%\Cover.cs" "%src%\RuntimePanel.cs" "%src%\LarpCity.cs" "%src%\RuntimeFiles.cs" "%src%\SourceBuild.cs" /main:ViceVisor /define:VICE_DASHBOARD /resource:"%src%\mods\gallery\mandy-01.jpg",mandy-01.jpg /resource:"%src%\mods\gallery\mandy-02.jpg",mandy-02.jpg /resource:"%src%\mods\gallery\mandy-03.jpg",mandy-03.jpg /resource:"%src%\mods\gallery\mandy-04.jpg",mandy-04.jpg /resource:"%src%\mods\gallery\mandy-05.jpg",mandy-05.jpg /resource:"%src%\mods\gallery\mandy-06.jpg",mandy-06.jpg /resource:"%src%\mods\gallery\mandy-07.jpg",mandy-07.jpg /resource:"%src%\mods\gallery\mandy-08.jpg",mandy-08.jpg /resource:"%src%\mods\gallery\mandy-09.jpg",mandy-09.jpg "%src%\mods\*.cs"
if errorlevel 1 goto clean
"%compiler%" /nologo /target:winexe /optimize+ /langversion:5 /utf8output /codepage:65001 /r:System.Web.Extensions.dll /r:System.Windows.Forms.dll /r:System.Net.Http.dll /r:System.Drawing.dll /r:System.Xml.dll /r:System.Core.dll /resource:"%~dp0crates\larp-gpu\src\overlay\visor\mascot.rgba",mascot.rgba /resource:"%src%\mods\gallery\mandy-01.jpg",mandy-01.jpg /resource:"%src%\mods\gallery\mandy-02.jpg",mandy-02.jpg /resource:"%src%\mods\gallery\mandy-03.jpg",mandy-03.jpg /resource:"%src%\mods\gallery\mandy-04.jpg",mandy-04.jpg /resource:"%src%\mods\gallery\mandy-05.jpg",mandy-05.jpg /resource:"%src%\mods\gallery\mandy-06.jpg",mandy-06.jpg /resource:"%src%\mods\gallery\mandy-07.jpg",mandy-07.jpg /resource:"%src%\mods\gallery\mandy-08.jpg",mandy-08.jpg /resource:"%src%\mods\gallery\mandy-09.jpg",mandy-09.jpg /win32icon:"%src%\ViceVisor-Mods.ico" /out:"%manager%" "%src%\mods\*.cs" /r:System.IO.Compression.dll "%src%\RuntimeFiles.cs"
if errorlevel 1 goto clean
"%compiler%" /nologo /target:exe /platform:x64 /optimize+ /r:System.Web.Extensions.dll /r:System.Net.Http.dll /r:Microsoft.CSharp.dll /resource:"%key%",ReleaseKey.xml /resource:"%launcher%",ViceVisor-Launch.exe /resource:"%manager%",ViceVisor-Mods.exe /resource:"%src%\ViceVisor-Sunset.ico",ViceVisor-Sunset.ico /out:"%setup%" "%~dp0installer\Setup.cs" "%~dp0installer\DesktopShortcut.cs" "%src%\Updates.cs"
if errorlevel 1 goto clean
if /i "%~1"=="--build-check" goto verified
"%setup%" %mode%
set "result=%errorlevel%"
goto clean

:verified
set "result=0"

:clean
if exist "%setup%" del /q "%setup%"
if exist "%manager%" del /q "%manager%"
if exist "%launcher%" del /q "%launcher%"
rmdir "%stage%"
goto finish

:unsupported
echo Vice Visor requires 64-bit Windows and the .NET Framework 4 compiler.

:finish
if not "%result%"=="0" echo Setup stopped. Read the message above and docs\install.md for help.
if "%~1"=="" pause
exit /b %result%
