# RustE

[English](../../README.md) · [Otros idiomas](../../README.md#languages)

RustE es un entorno de ejecución escrito en Rust para agentes de IA que usan herramientas. Está pensado para trabajar en local. Puedes lanzar un agente desde la terminal o integrar el motor en una aplicación Rust con el SDK y aportar tus propias herramientas y tu sistema de almacenamiento.

## Qué puedes hacer

- Define en un perfil el directorio de trabajo, las instrucciones del sistema, el servidor del modelo y las herramientas permitidas. Revisa los permisos en una terminal y apruébalos. Después puedes usar ese perfil en una sesión interactiva o automatizarlo sin terminal.
- Da al agente acceso para listar, leer y buscar archivos del proyecto. Si habilitas la escritura, el registro del espacio de trabajo permite deshacer los cambios admitidos.
- Añade herramientas MCP locales con acceso aislado al sistema de archivos. Las conexiones directas a la red requieren autorización expresa y dejan metadatos en un informe privado. El arranque, la inspección y la aprobación funcionan sin conexión.

## Primeros pasos en Linux

Descarga el archivo para Linux x86-64 y `SHA256SUMS` desde [GitHub Releases](https://github.com/KertarTheDev/RustE/releases). El ejecutable de v0.1.0 requiere glibc 2.39 o posterior y un kernel con `openat2` y procfs. Las herramientas integradas funcionan sin Bubblewrap ni slirp4netns.

~~~sh
sha256sum --strict --ignore-missing --check SHA256SUMS &&
  tar -xzf ruste-v0.1.0-linux-x86_64.tar.gz &&
  ./ruste-v0.1.0-linux-x86_64/ruste init my-agent &&
  cd my-agent
~~~

En `ruste.toml`, indica la URL de tu servidor de inferencia compatible con OpenAI en `model.base_url` y el nombre del modelo en `model.model`. Si lo ejecutas en tu equipo, la URL podría ser `http://127.0.0.1:8080/v1`. Configura `RUSTE_API_KEY` como variable de entorno si el servidor pide una clave. Escribe las instrucciones para el agente en `SYSTEM.md`.

~~~sh
../ruste-v0.1.0-linux-x86_64/ruste doctor
../ruste-v0.1.0-linux-x86_64/ruste permissions
../ruste-v0.1.0-linux-x86_64/ruste run
~~~

Cuando aparezca la solicitud, revisa y aprueba el perfil. Luego escribe una tarea. La [guía de usuario en inglés](../user.md) explica cómo ejecutar RustE sin terminal, deshacer cambios y preparar las extensiones MCP.

## Integra RustE en tu aplicación

El SDK sin conexión incluye las bibliotecas, las dependencias con versiones fijadas y una aplicación de ejemplo independiente. Con Rust 1.89 o posterior, ejecuta este ejemplo de eco desde el SDK extraído. Funciona sin un servidor de modelos.

~~~sh
cargo run --locked --offline -p local-agent-core --example echo -- hello
~~~

[Guía de integración](../embedding.md) · [Configuración](../configuration.md) · [Proceso de publicación](../release.md)

## Proyecto y soporte

RustE se distribuye bajo la licencia MIT. Los componentes derivados de Pi conservan sus avisos de derechos de autor y referencias de origen. Las dependencias de terceros mantienen sus propias licencias.

[Historial de cambios](../../CHANGELOG.md) · [Cómo contribuir](../../CONTRIBUTING.md) · [Código de conducta](../../CODE_OF_CONDUCT.md) · [Informar de un problema de seguridad](../../SECURITY.md) · [Licencia](../../LICENSE) · [Créditos](../attribution.md)
