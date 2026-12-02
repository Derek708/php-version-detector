# PHP Version Detector

Una aplicación de escritorio para revisar qué información pública muestra una web sobre PHP.

La idea es sencilla: pegas una URL, la aplicación consulta sus cabeceras y una parte pequeña de la respuesta, y te dice si ha encontrado una versión de PHP. También enseña las pruebas y el tiempo que ha tardado.

## Por qué hice este proyecto

Cuando sale un parche de seguridad de PHP, una de las primeras dudas es si el cambio ya se ha aplicado y si la web sigue enseñando una versión antigua. A veces la respuesta aparece en una cabecera como `X-Powered-By`. Otras veces no aparece nada.

Quería una forma rápida de comprobarlo sin montar un servidor PHP, sin copiar comandos cada vez y sin confiar en un resultado que no explique de dónde ha salido. Por eso la aplicación muestra el dato que encontró y no inventa una versión si no hay pruebas.

## Qué hace

- Envía una petición `HEAD`, parecida a ejecutar `curl -I URL`.
- Envía un `GET` pequeño para buscar señales públicas que no estén en las cabeceras.
- Revisa cabeceras y contenido de texto.
- Muestra la URL final, el estado HTTP, el tiempo, las IP usadas y las redirecciones.
- Explica si la prueba es fuerte o si solo es una pista.

## Qué no hace

- No intenta explotar vulnerabilidades.
- No puede garantizar que una web use o no use PHP.
- No analiza `localhost`, redes privadas ni servidores internos.
- No manda las URLs a un servidor del proyecto. La conexión sale de tu equipo hacia la URL que indiques.

Una CDN, un proxy o varios servidores pueden ocultar o cambiar la información. Si no aparece una versión, el resultado significa “no hay evidencia pública”, no “el sitio está seguro”.

## Seguridad

La herramienta bloquea por defecto las direcciones locales y privadas. Esto evita que una URL escrita por error pueda consultar un router, una intranet o un servicio interno del ordenador.

También limita los puertos a 80 y 443, valida cada redirección, mantiene la comprobación de certificados TLS y corta las respuestas grandes. Son límites normales para una aplicación que abre conexiones a URLs introducidas por una persona.

Úsala únicamente con webs que tengas permiso para revisar.

## Uso

1. Abre **PHP Version Detector**.
2. Pega una URL completa, por ejemplo `https://ejemplo.com`.
3. Pulsa **Inspeccionar**.
4. Mira el veredicto, las pruebas y el registro de solicitudes.

## Descargar e instalar

Las versiones preparadas para usar estarán en [Releases](https://github.com/Derek708/php-version-detector/releases).

### Windows

Descarga el instalador `.exe` o `.msi`, ábrelo y sigue los pasos. Después podrás abrir la aplicación desde el menú Inicio.

### macOS y Linux

Cuando haya paquetes para estas plataformas, estarán también en Releases. En macOS puede aparecer un aviso la primera vez si la aplicación no está firmada. En Linux, usa el paquete que corresponda a tu distribución.

## Ejecutarlo desde el código

Necesitas Node.js, pnpm y Rust instalados.

```powershell
pnpm install
pnpm tauri dev
```

Para comprobar el proyecto:

```powershell
pnpm check
cargo test --manifest-path src-tauri/Cargo.toml
```

Para crear instaladores:

```powershell
pnpm tauri build
```

Los archivos se guardan en `src-tauri/target/release/bundle`.

## Publicar una versión

El proyecto tiene una acción de GitHub que comprueba la interfaz y las pruebas de Rust. Al subir una etiqueta que empiece por `v`, por ejemplo `v1.0.0`, prepara una versión borrador con los instaladores.

Antes de hacerla pública, prueba al menos el instalador de Windows y revisa que los archivos tengan el nombre y la versión correctos.

## Tecnologías

- Tauri 2 para la aplicación de escritorio.
- Rust para las conexiones y las reglas de seguridad.
- Vite y JavaScript para la interfaz.

## Licencia

MIT. Consulta [LICENSE](LICENSE).

## Problemas de seguridad

Si encuentras un problema de seguridad, mira primero [SECURITY.md](SECURITY.md). No publiques detalles que puedan servir para atacar a otras personas.
