# Image Docker de D2R Save Manager : backend Spring Boot qui sert aussi le front compilé, sur un seul port.
# Contexte de construction : la racine du dépôt.
#   docker build -f installer/linux/Dockerfile -t d2r-save-manager:<version> .
#
# Volumes : /saves (sauvegardes du jeu, lues et réorganisées par l'archivage), /data (réglages, cache, base H2).
# Le conteneur peut tourner sous n'importe quel UID (docker run --user) : tout ce qu'il écrit est dans les volumes.

# ---------------------------------------------------------------- front
FROM node:22-bookworm-slim AS front
WORKDIR /src/frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY frontend/ ./
RUN npm run build

# ---------------------------------------------------------------- backend
FROM maven:3.9-eclipse-temurin-21 AS back
WORKDIR /src/backend
COPY backend/pom.xml ./
RUN mvn -q -B dependency:go-offline
COPY backend/src ./src
RUN mvn -q -B package -DskipTests

# ---------------------------------------------------------------- exécution
FROM eclipse-temurin:21-jre
WORKDIR /app
COPY --from=back /src/backend/target/d2r-save-manager.jar /app/d2r-save-manager.jar
COPY --from=front /src/frontend/dist /app/web
# Dans le conteneur, l'application écoute sur toutes les interfaces : c'est la publication du port
# (docker-compose.yml : 127.0.0.1 par défaut) qui limite l'accès à la machine hôte.
ENV SERVER_ADDRESS=0.0.0.0 \
    PORT=8080 \
    SPRING_WEB_RESOURCES_STATIC_LOCATIONS=file:/app/web/ \
    D2R_SAVES_DIR=/saves \
    D2R_BACKUP_DIR=/backups \
    D2R_DB_URL=jdbc:h2:file:/data/db/d2r \
    HOME=/data
EXPOSE 8080
VOLUME ["/data"]
HEALTHCHECK --interval=30s --timeout=5s --start-period=60s \
  CMD wget -q -O /dev/null http://127.0.0.1:8080/api/status || curl -fsS -o /dev/null http://127.0.0.1:8080/api/status || exit 1
ENTRYPOINT ["java", "-Xmx1g", "-Dfile.encoding=UTF-8", "-Dd2r.settings-file=/data/settings.json", "-jar", "/app/d2r-save-manager.jar"]
