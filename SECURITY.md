# Política de Seguridad

## Arquitectura de privacidad local

`pala` está diseñado para ejecutarse localmente en el equipo del usuario:

1. **Almacenamiento fuera del repositorio:** la base de datos SQLite (`pala.db`, `-wal`, `-shm`) se guarda por defecto en el directorio local de aplicaciones del sistema operativo (`directories::ProjectDirs`), nunca dentro de la carpeta del código fuente.
2. **Claves de API:** tu `GEMINI_API_KEY` puede suministrarse por variable de entorno (`GEMINI_API_KEY`) o guardarse localmente en la tabla `app_settings` de tu SQLite local. La API HTTP nunca expone la clave completa de vuelta al navegador (solo un prefijo/sufijo enmascarado).
3. **Exposición de red:** `pala serve` escucha por defecto en `127.0.0.1` y restringe CORS estrictamente a `http://localhost*` y `http://127.0.0.1*`. **No expongas `pala serve` directamente a internet público** (`--host 0.0.0.0`) sin un proxy inverso con TLS y autenticación.

## Reporte de vulnerabilidades

Si encuentras una vulnerabilidad de seguridad, por favor **no abras un issue público** con detalles explotables. Abre un reporte privado mediante **GitHub Security Advisories** en este repositorio o contacta directamente al mantenedor.
