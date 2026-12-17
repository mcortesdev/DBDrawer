# Instalación y arranque

Para el [editor nativo](../01-arquitectura/nativa.md) en Windows se necesita Rust estable con soporte de edición 2024, las herramientas de compilación de Visual Studio para C++ y el SDK de Windows. Ejecutar `cargo run --locked --release` en la raíz. Cargo descarga las dependencias en la primera compilación. La interfaz usa OpenGL.

## Instaladores nativos

Descarga el paquete de tu sistema desde [GitHub Releases](https://github.com/mcortesdev/DBDrawer/releases). La primera instalación nativa es manual. Las siguientes se pueden solicitar desde [Configuración](../01-arquitectura/nativa.md#actualizaciones-nativas).

| Sistema | Instalación y reinicio |
|---|---|
| Windows x64 | EXE de NSIS por usuario en `%LOCALAPPDATA%\Programs\DBDrawer Native`. Crea un acceso en Inicio. |
| Linux x64 | DEB construido en Ubuntu 24.04. Requiere una distribución compatible y `pkexec` con agente de autorización para actualizar mediante dpkg. Ejecutable en `/usr/bin/dbdrawer-native`. Para compilar se necesitan pkg-config y libssl-dev. |
| macOS Intel y Apple Silicon | PKG universal que instala `/Applications/DBDrawer.app`. La actualización usa el instalador del sistema con autorización administrativa. |

Consulta las [limitaciones de firma de plataforma](comandos.md#firma-de-actualizaciones).

## Compilar desde el repositorio

El editor se compila con Cargo sin instalar paquetes npm. En macOS se usan las herramientas de Xcode para el paquete universal. En Linux consulta los paquetes de desarrollo del [workflow](../../.github/workflows/desktop.yml). En Windows, NSIS es necesario para crear el instalador. Node.js se utiliza para los [scripts de distribución](comandos.md#integración-continua).
