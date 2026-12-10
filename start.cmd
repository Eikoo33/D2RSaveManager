@echo off
rem Starts the Rust backend from a Windows terminal, on the user's real data (saves folder and data
rem folder of the installed application), and serves the built front end on http://127.0.0.1:%PORT%.
rem Builds what is missing first: the Rust release build (cargo is incremental) and the front end
rem (npm ci if node_modules is missing, npm run build if dist is missing or REBUILD=1).
rem node_modules is platform-specific: if it was installed from WSL, delete it before building here.
rem Variables: D2R_SAVES_DIR (saves folder), PORT (default 8080), REBUILD=1 (rebuild the front end).
rem Extra arguments are passed to the server (for example --d2r.settings-file=C:\tmp\settings.json --d2r.tray=false).
rem The server runs in the foreground, in this console: Ctrl+C stops it cleanly.
setlocal
set "ROOT=%~dp0"
set "RUN=%ROOT%.run"
if not defined PORT set "PORT=8080"
if not exist "%RUN%" mkdir "%RUN%"

where cargo >nul 2>nul || (echo cargo not found ^(install rustup^) & exit /b 1)

echo Building the backend (cargo build --release)...
pushd "%ROOT%backend" || exit /b 1
cargo build --release --locked -p d2r-server || (popd & exit /b 1)
popd

set "DIST=%ROOT%frontend\dist"
set "BUILD_FRONT="
if "%REBUILD%"=="1" set "BUILD_FRONT=1"
if not exist "%DIST%\index.html" set "BUILD_FRONT=1"
if defined BUILD_FRONT (
  where npm >nul 2>nul || (echo Node.js not found & exit /b 1)
  pushd "%ROOT%frontend" || exit /b 1
  if not exist node_modules (
    echo Installing the front-end dependencies...
    call npm ci --no-audit --no-fund || (popd & exit /b 1)
  )
  echo Building the front end ^(npm run build^)...
  call npm run build || (popd & exit /b 1)
  popd
)

rem Run copies, so that a rebuild while the server runs does not disturb it
copy /y "%ROOT%backend\target\release\d2r-server.exe" "%RUN%\d2r-server.exe" >nul || exit /b 1
if exist "%RUN%\web" rmdir /s /q "%RUN%\web"
xcopy /e /i /q "%DIST%" "%RUN%\web" >nul || exit /b 1

set "WEB=%RUN:\=/%/web/"

echo Starting the backend on http://127.0.0.1:%PORT% (Ctrl+C to stop)
echo   If the application already runs on the same data folder, its interface opens instead.
cd /d "%RUN%"
if defined D2R_SAVES_DIR (
  "%RUN%\d2r-server.exe" --server.port=%PORT% "--spring.web.resources.static-locations=file:%WEB%" "--d2r.saves-dir=%D2R_SAVES_DIR%" %*
) else (
  "%RUN%\d2r-server.exe" --server.port=%PORT% "--spring.web.resources.static-locations=file:%WEB%" %*
)
