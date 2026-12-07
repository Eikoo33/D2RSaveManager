#!/usr/bin/env bash
# Lance le backend Java (port 8080) et le front web (port 5173).
# Variables utiles : D2R_SAVES_DIR (dossier des sauvegardes), PORT, FRONT_PORT, REBUILD=1
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
RUN="$ROOT/.run"; mkdir -p "$RUN"

# Outils installés localement dans ~/.local/opt, sinon ceux du PATH
OPT="$HOME/.local/opt"
# JDK de la version du pom (java.version)
JAVA_FEATURE="$(sed -n 's/.*<java.version>\(.*\)<\/java.version>.*/\1/p' "$ROOT/backend/pom.xml")"
for d in "$OPT"/jdk-"$JAVA_FEATURE".*; do [ -x "$d/bin/java" ] && export JAVA_HOME="$d" && PATH="$d/bin:$PATH"; done
for d in "$OPT"/apache-maven-*; do [ -x "$d/bin/mvn" ] && PATH="$d/bin:$PATH"; done
for d in "$OPT"/node-v*; do [ -x "$d/bin/node" ] && PATH="$d/bin:$PATH"; done
export PATH
command -v java >/dev/null || { echo "Java $JAVA_FEATURE introuvable"; exit 1; }
command -v npm  >/dev/null || { echo "Node.js introuvable"; exit 1; }

PORT="${PORT:-8080}"; FRONT_PORT="${FRONT_PORT:-5173}"
JAR="$ROOT/backend/target/d2r-save-manager.jar"

# Construit le backend si le jar manque ou si les sources ont changé
if [ "${REBUILD:-0}" = 1 ] || [ ! -f "$JAR" ] || [ -n "$(find "$ROOT/backend/src" "$ROOT/backend/pom.xml" -newer "$JAR" -print -quit)" ]; then
  echo "▸ Compilation du backend…"
  MVN=mvn; command -v mvn >/dev/null || MVN="$ROOT/backend/mvnw"
  (cd "$ROOT/backend" && "$MVN" -q -B package -DskipTests)
fi
if [ ! -d "$ROOT/frontend/node_modules" ]; then
  echo "▸ Installation des dépendances du front…"
  (cd "$ROOT/frontend" && npm ci --no-audit --no-fund)
fi

stop() {
  for f in "$RUN"/*.pid; do [ -f "$f" ] && kill "$(cat "$f")" 2>/dev/null || true; rm -f "$f"; done
}
trap stop EXIT INT TERM
stop

echo "▸ Démarrage du backend sur http://127.0.0.1:$PORT"
# on lance une copie du jar : une recompilation pendant que l'application tourne ne la perturbe pas
cp "$JAR" "$RUN/d2r-save-manager.jar"
PORT="$PORT" java -jar "$RUN/d2r-save-manager.jar" > "$RUN/backend.log" 2>&1 &
echo $! > "$RUN/backend.pid"
for _ in $(seq 60); do
  curl -sf "http://127.0.0.1:$PORT/api/status" >/dev/null 2>&1 && break
  kill -0 "$(cat "$RUN/backend.pid")" 2>/dev/null || { echo "Le backend s'est arrêté :"; tail -20 "$RUN/backend.log"; exit 1; }
  sleep 1
done

echo "▸ Démarrage du front sur http://localhost:$FRONT_PORT"
(cd "$ROOT/frontend" && BACKEND_URL="http://127.0.0.1:$PORT" FRONT_PORT="$FRONT_PORT" exec node node_modules/vite/bin/vite.js --port "$FRONT_PORT" --strictPort) > "$RUN/front.log" 2>&1 &
echo $! > "$RUN/front.pid"
sleep 2
echo
echo "  ➜ Ouvrez http://localhost:$FRONT_PORT   (journaux : $RUN/*.log — Ctrl+C pour arrêter)"
wait
