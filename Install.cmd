@echo off
setlocal
cd /d "%~dp0"
set "DEST=%LOCALAPPDATA%\LC Solve"
if not exist "%DEST%" mkdir "%DEST%" || goto failed
if exist Cargo.toml (
  cargo build --release --locked || goto failed
  cd target\release
)
copy /y lc-solve.exe "%DEST%\" || goto failed
copy /y lc-solve-app.exe "%DEST%\" || goto failed
powershell -NoProfile -Command "$s = (New-Object -ComObject WScript.Shell).CreateShortcut([IO.Path]::Combine([Environment]::GetFolderPath('Desktop'),'LC Solve.lnk')); $s.TargetPath = [IO.Path]::Combine($env:DEST,'lc-solve-app.exe'); $s.Save()" || goto failed
start "" "%DEST%\lc-solve-app.exe"
exit /b 0
:failed
echo Close LC Solve and try again. Source builds require Rust and Visual Studio C++ tools.
pause
exit /b 1
