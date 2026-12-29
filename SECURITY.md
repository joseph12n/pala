# Política de Seguridad

## Arquitectura de privacidad local

`pala` está diseñado para ejecutarse localmente en el equipo del usuario:

1. **Almacenamiento local por defecto:** la base de datos SQLite (`pala.db`, `-wal`, `-shm`) se guarda por defecto en el directorio de datos de aplicaciones del sistema operativo resuelto por `directories::ProjectDirs::from("dev", "joseph12n", "pala")` (con respaldo en `data/pala.db` si el entorno no expone un directorio de datos, o la ruta que indiques explícitamente con `--db`).
2. **Claves de API:** tu `GEMINI_API_KEY` puede suministrarse por variable de entorno (`GEMINI_API_KEY`) o guardarse localmente en la tabla `app_settings` de tu SQLite local. La API HTTP nunca expone la clave completa de vuelta al navegador (solo un prefijo/sufijo enmascarado).
3. **Exposición de red:** `pala serve` escucha por defecto en `127.0.0.1` y valida los orígenes CORS mediante parseo exacto de URL (`http` + host exacto `localhost`, `127.0.0.1` o `[::1]`, rechazando dominios como `http://localhost.evil.com`). **No expongas `pala serve` directamente a internet público** (`--host 0.0.0.0`) sin un proxy inverso con TLS y autenticación.

## Reporte de vulnerabilidades

Si encuentras una vulnerabilidad de seguridad, por favor **no abras un issue público** con detalles explotables. Abre un reporte privado mediante **GitHub Security Advisories** en este repositorio o contacta directamente al mantenedor.
