@echo off
setlocal EnableExtensions

rem lld-link is faster than link.exe, but unlike it does not discover the MSVC toolset or Windows SDK libs,
rem so LIB is set by hand. rustc cannot run .ps1

set "VS_COMPONENT=Microsoft.VisualStudio.Component.VC.Tools.x86.x64"
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if not exist "%VSWHERE%" (
  echo gram: could not find vswhere.exe at "%VSWHERE%".
  echo gram: install VS 2022 Build Tools or Community with the C++ workload.
  exit /b 1
)

set "VSINSTALL="
for /f "usebackq delims=" %%I in (`"%VSWHERE%" -latest -products * -requires %VS_COMPONENT% -property installationPath`) do (
  set "VSINSTALL=%%I"
)
if not defined VSINSTALL (
  echo gram: could not locate a Visual Studio installation with the x64 MSVC tools.
  echo gram: install the "Desktop development with C++" workload ^(component: %VS_COMPONENT%^).
  exit /b 1
)

set "MSVC_TOOLS=%VSINSTALL%\VC\Tools\MSVC"
if not exist "%MSVC_TOOLS%" (
  echo gram: MSVC tools directory not found: "%MSVC_TOOLS%".
  exit /b 1
)

set "MSVC_VER="
for /f "delims=" %%I in ('dir /b /ad "%MSVC_TOOLS%" ^| "%SystemRoot%\System32\sort.exe" /r') do (
  set "MSVC_VER=%%I"
  goto :msvc_version_found
)
:msvc_version_found
if not defined MSVC_VER (
  echo gram: no MSVC toolset found under "%MSVC_TOOLS%".
  exit /b 1
)

set "MSVC_ROOT=%MSVC_TOOLS%\%MSVC_VER%"

rem Cargo does not pass RUSTC to rustdoc, and rustc may not be on PATH
if not defined RUSTC (
  if defined CARGO (
    for %%I in ("%CARGO%") do if exist "%%~dpIrustc.exe" set "RUSTC=%%~dpIrustc.exe"
  )
)
if not defined RUSTC set "RUSTC=rustc"
set "RUST_HOST_LIB="
for /f "usebackq delims=" %%I in (`"%RUSTC%" --print target-libdir`) do set "RUST_HOST_LIB=%%I"
if not defined RUST_HOST_LIB (
  echo gram: could not locate the active Rust toolchain's libraries.
  exit /b 1
)
rem Without --target this is always the host toolchain
set "LINK_EXE=%RUST_HOST_LIB%\..\bin\rust-lld.exe"
if not exist "%LINK_EXE%" (
  echo gram: Rust's bundled linker not found at "%LINK_EXE%".
  exit /b 1
)

set "KITS_LIB=%ProgramFiles(x86)%\Windows Kits\10\Lib"
if not exist "%KITS_LIB%" (
  echo gram: Windows SDK not found at "%KITS_LIB%".
  echo gram: install the Windows 10/11 SDK component in Visual Studio Installer.
  exit /b 1
)

set "SDK_VER="
for /f "delims=" %%I in ('dir /b /ad "%KITS_LIB%" ^| "%SystemRoot%\System32\sort.exe" /r') do (
  if exist "%KITS_LIB%\%%I\um\x64\kernel32.lib" (
    set "SDK_VER=%%I"
    goto :sdk_found
  )
)
:sdk_found
if not defined SDK_VER (
  echo gram: Windows SDK x64 libraries missing ^(kernel32.lib not found^).
  exit /b 1
)

set "LIB=%MSVC_ROOT%\lib\x64;%KITS_LIB%\%SDK_VER%\um\x64;%KITS_LIB%\%SDK_VER%\ucrt\x64;%LIB%"

rem Windows gives the main thread 1 MiB, Linux and macOS give 8 MiB
if not defined GRAM_LINK_STACK_RESERVE set "GRAM_LINK_STACK_RESERVE=8388608"

if /i "%~1"=="-flavor" (
  "%LINK_EXE%" %* /STACK:%GRAM_LINK_STACK_RESERVE%
) else (
  "%LINK_EXE%" -flavor link /STACK:%GRAM_LINK_STACK_RESERVE% %*
)
exit /b %ERRORLEVEL%
