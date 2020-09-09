@echo off

set PROJECT_PATH=%1
set MANIFEST_PATH=%PROJECT_PATH%\Cargo.toml

rem ----------------------------------------------------
:selectConfig
rem ----------------------------------------------------

if %2. == Debug.    ( set CONFIG_FLAG=          && goto selectTarget )
if %2. == Release.  ( set CONFIG_FLAG=--release && goto selectTarget )

echo Invalid Configuration
pause
exit /B 2

rem ----------------------------------------------------
:selectTarget
rem ----------------------------------------------------

if %3. == Win32.    ( set TARGET=i686-uwp-windows-msvc   && goto buildCore )
if %3. == x64.      ( set TARGET=x86_64-uwp-windows-msvc && goto buildCore )

rem TODO: ARM targets

echo Invalid Target
pause
exit /B 3

rem ----------------------------------------------------
:error
rem ----------------------------------------------------

rem Trim whitespace
set TARGET=%TARGET: =%

rem Delete gbemu.dll and gbemu.dll.lib to trigger a build error
del %PROJECT_PATH%\target\%TARGET%\%2\gbemu.dll
del %PROJECT_PATH%\target\%TARGET%\%2\gbemu.dll.lib
pause
exit /B 5

rem ----------------------------------------------------
:buildCore
rem ----------------------------------------------------

cargo build --manifest-path %MANIFEST_PATH% -Z build-std=std --target %TARGET% %CONFIG_FLAG%
if %ERRORLEVEL% NEQ 0 ( goto error )

