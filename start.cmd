@echo off
rem Lance le backend Java (port 8080) et le front web (port 5173) sous Windows.
rem Prérequis : Java 21 et Node.js 20+ dans le PATH.
setlocal
set ROOT=%~dp0
if not exist "%ROOT%backend\target\d2r-save-manager.jar" (
  echo Compilation du backend...
  pushd "%ROOT%backend" && call mvnw.cmd -q -B package -DskipTests && popd
)
if not exist "%ROOT%frontend\node_modules" (
  echo Installation des dependances du front...
  pushd "%ROOT%frontend" && call npm ci --no-audit --no-fund && popd
)
start "D2R Save Manager - backend" java -jar "%ROOT%backend\target\d2r-save-manager.jar"
pushd "%ROOT%frontend"
start "" http://localhost:5173
call npx vite --port 5173 --strictPort
popd
