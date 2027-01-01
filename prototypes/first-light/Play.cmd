@echo off
setlocal
pushd "%~dp0" || exit /b 1
set "CARGO_TARGET_DIR=%~dp0target"
cargo build --release --locked
if errorlevel 1 goto failed
"%~dp0target\release\first-light.exe" %*
if errorlevel 1 goto failed
popd
exit /b 0
:failed
echo First Light could not start. Check the message above.
popd
pause
exit /b 1
