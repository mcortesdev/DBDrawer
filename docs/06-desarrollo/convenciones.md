# Convenciones de mantenimiento

## Nombres y límites

| Ámbito | Patrón del repositorio |
|---|---|
| Scripts de interfaz | Archivos kebab-case, funciones camelCase, carga clásica con defer. Evita redefinir globales. |
| Estado | `db` para documento, `prefs` para dispositivo, conjuntos y variables aparte para selección y cámara |
| Acciones | `data-action` nombra una clave de `actions`. El contenedor con `data-id` identifica la entidad. |
| Identificadores | `uid()` para objetos nuevos. Nombres SQL validados aparte del ID. |
| Código de build | Módulos ES en `tools/*.mjs`, salidas en `src/vendor` |
| Rust | Crate `dbdrawer_lib`, módulo `workspace`, comandos snake_case, `Result<T, String>` y tipos serializables |
| Documentación | Español, rutas relativas, carpetas numeradas, slug kebab-case, enlace a código y alcance de pruebas |

## Ejemplos

| Caso | ✅ Mantener | ❌ Evitar |
|---|---|---|
| Editar una tabla | `commit(()=>Object.assign(t,data))` | Cambiar `db` y llamar solo a `render` |
| Terminar un arrastre | Entregar la instantánea anterior a `commit` | Capturar el estado cuando el movimiento ya terminó |
| Mostrar un nombre | `node.textContent = name` o `esc(name)` en el contexto HTML previsto | Concatenar texto de proyecto sin escape en innerHTML |
| Abrir una ruta | Comprobar `Files` o `LastExport` en Rust según operación | Confiar en una ruta por venir de la interfaz |
| Añadir una preferencia | Validar la lectura anterior y establecer valor inicial | Exigir que todos los perfiles antiguos ya tengan la clave |
| Cambiar el PDF | Editar `tools/pdf.mjs` y regenerar | Modificar el minificado directamente |

## No hacer

- No tratar la firma textual de una rutina como lista separada por comas sin considerar comillas y precisión decimal.
- No usar las dependencias detectadas en SQL como si fueran FK ni actualizar cuerpos arbitrariamente al renombrar tablas.
- No prometer validación SQL completa. El editor permite guardar borradores.
- No omitir la comprobación de contenido previo al guardar ni ignorar el resultado de cancelación.
- No añadir un botón de formato sin revisar selección, vista previa, exportación nativa, extensión admitida y alternativa web.
- No incluir secretos, datos de proyectos reales ni rutas privadas en ejemplos o capturas.

Antes de cerrar un cambio, aplica la guía de sincronización de tu asistente. En Codex, usa [`$update-documentation`](../../.agents/skills/update-documentation/SKILL.md) según [AGENTS.md](../../AGENTS.md). En Cursor, usa [su propia guía](../../.cursor/skills/update-documentation/SKILL.md).
