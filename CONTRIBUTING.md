# Guía de Contribución

¡Gracias por tu interés en contribuir a **`pala`**!

## Flujo de trabajo

1. Crea una rama descriptiva desde `main` usando prefijos estándar (`feat/<tema>`, `fix/<tema>`, `docs/<tema>`, `refactor/<tema>`, `test/<tema>`, `chore/<tema>`).
2. Usa **Conventional Commits** (`feat(search): ...`, `fix(ui): ...`, `docs(readme): ...`) con cambios atómicos y enfocados.
3. Nunca incluyas secretos, archivos `.env`, claves de API ni bases de datos locales (`.db`, `-wal`, `-shm`).

## Verificación local antes de abrir un PR

```bash
# 1. Compilar y validar tipos del frontend TypeScript
cd web
npm install
npm run build
cd ..

# 2. Correr suite de pruebas unitarias de Rust
cargo test

# 3. Verificar compilación release con UI embebida
cargo build --release
```
