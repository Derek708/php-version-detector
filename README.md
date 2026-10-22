# PHP Version Detector

Aplicación de escritorio para analizar qué señales públicas expone una URL sobre la versión de PHP que podría estar utilizando. Está pensada para auditorías defensivas y para comprobar una corrección después de actualizar un servidor.

No es un escáner de vulnerabilidades ni intenta explotar nada. Su trabajo es claro: hacer una consulta HTTP segura, registrar lo que el servidor devuelve y explicar el resultado con pruebas.

## Por qué existe

Una cabecera como `X-Powered-By: PHP/8.2.34` puede parecer un detalle menor, pero permite a un tercero saber exactamente qué software hay detrás de un sitio. Cuando se publica una corrección de seguridad de PHP, esa información facilita identificar servidores que quizá todavía no se han actualizado.

El proyecto nace para verificar, de forma rápida y transparente, si una web revela esa información después de aplicar una actualización. También ayuda a comprobar que un cambio de configuración ha ocultado una cabecera innecesaria.

El resultado nunca debe interpretarse como una garantía absoluta: una web puede usar una CDN, un proxy, varios servidores o simplemente ocultar la versión. La aplicación indica qué dato observó, dónde lo observó y cuánta confianza merece.

## Por qué es una aplicación de escritorio

La primera idea era una web en PHP. Para publicar el proyecto en GitHub, una aplicación de escritorio resulta más útil:

- No necesita levantar PHP ni un servidor local para usarla.
- La petición sale desde el equipo de la persona que ejecuta la aplicación, no desde un servidor compartido.
- Puede distribuirse como instalador para Windows, macOS y Linux.
- La validación de la URL y de la red vive en el núcleo nativo, no en JavaScript del navegador.

El objetivo principal es Windows, con el mismo código preparado también para macOS y Linux.

## Seguridad incorporada

Analizar una URL es una operación de red y debe tratarse con cuidado. PHP Version Detector incorpora estas medidas:

- Solo acepta direcciones HTTP y HTTPS, sin credenciales en la URL, sin fragmentos y con una longitud limitada.
- Solo permite los puertos web habituales: 80 y 443.
- Resuelve el dominio antes de conectar y rechaza direcciones internas, privadas, de bucle local, enlace local, multicast, documentación y metadatos de nube.
- Fija la conexión a las IP públicas verificadas. Esto reduce el riesgo de que un cambio de DNS redirija la petición a una red interna.
- No utiliza la configuración de proxy del sistema para estas peticiones.
- Mantiene la comprobación TLS activa y usa las autoridades de certificación del sistema; no acepta certificados inseguros.
- Sigue redirecciones una a una, las valida de nuevo y corta tras cinco saltos.
- Aplica límites de conexión y de petición, y lee como máximo 256 KiB del cuerpo de la respuesta.
- No ejecuta HTML, scripts ni contenido remoto: todo lo recibido se muestra como texto.

Estas defensas reducen riesgos habituales, pero no sustituyen las reglas de red de una organización ni convierten un destino externo en confiable. Úsala únicamente con URLs que estés autorizado a revisar.

## Cómo funciona

1. Pegas una URL pública, por ejemplo `https://ejemplo.com`.
2. La aplicación valida el formato, el protocolo y el puerto.
3. Resuelve el dominio y comprueba que todas sus IP sean públicas.
4. Hace una solicitud `HEAD`, equivalente a `curl -I`, para obtener cabeceras sin descargar la página.
5. Hace una segunda solicitud `GET` limitada para poder detectar indicios que no estén en las cabeceras.
6. Examina cabeceras como `X-Powered-By` y patrones públicos del HTML. Cada indicio queda asociado a su origen.
7. Muestra el veredicto, el nivel de confianza, el tiempo de cada paso, las IP usadas y las solicitudes realizadas.

Una cabecera de servidor con una versión concreta es una prueba fuerte. Un texto encontrado en el cuerpo es una pista menos fiable. Si no hay señales, el resultado correcto es “sin evidencia pública”, no “el sitio no usa PHP”.

## Uso normal

1. Abre la aplicación.
2. Escribe o pega la URL completa.
3. Pulsa **Analizar URL**.
4. Revisa el veredicto y las pruebas. La sección “Actividad de red” reproduce las consultas hechas y el detalle de cada respuesta.

No hay cuentas, telemetría ni envío de la URL a un servicio propio. La consulta se realiza directamente desde tu ordenador al destino indicado.

## Instalación para usuarios

Las versiones publicadas se encontrarán en la sección **Releases** del repositorio de GitHub.

### Windows

Descarga el instalador `.msi` o el ejecutable de instalación `.exe` que corresponda a tu equipo. Ejecútalo y sigue el asistente. Después abre **PHP Version Detector** desde el menú Inicio.

### macOS

Descarga el archivo `.dmg`, ábrelo y arrastra la aplicación a Aplicaciones. macOS puede pedir confirmación la primera vez si el binario no está firmado con un certificado de distribución.

### Linux

Descarga el paquete `.deb` para Debian/Ubuntu, `.rpm` para Fedora/openSUSE o el archivo AppImage si está disponible. Instálalo con el gestor de paquetes de tu distribución o ejecuta el AppImage tras darle permiso de ejecución.

## Desarrollo desde el código fuente

### Requisitos

- Node.js 20.19 o posterior (se recomienda una versión LTS actual).
- pnpm 11 o posterior.
- Rust 1.90 o posterior, instalado con rustup.
- En Windows, las herramientas de compilación de C++ de Visual Studio y WebView2 (Windows 10/11 normalmente ya lo incluye).
- En Linux, las dependencias de WebKitGTK que indica la documentación de Tauri.

### Preparación

```powershell
pnpm install
pnpm tauri dev
```

El primer comando instala las dependencias de la interfaz. El segundo abre la aplicación de escritorio en modo de desarrollo.

### Comprobaciones

```powershell
pnpm check
cargo test --manifest-path src-tauri/Cargo.toml
```

La primera comprobación construye la interfaz. La segunda ejecuta las pruebas del núcleo, incluidas las que verifican rangos de red bloqueados y la detección de una cabecera de PHP.

### Crear paquetes instalables

```powershell
pnpm tauri build
```

El comando genera automáticamente los iconos a partir del SVG y crea los paquetes de la plataforma actual. Los resultados quedan en `src-tauri/target/release/bundle`.

## Publicación en GitHub

El flujo de trabajo de GitHub Actions situado en `.github/workflows/build.yml` verifica la interfaz y las pruebas de Rust en Windows. Cuando se crea una etiqueta de versión o se ejecuta manualmente, prepara artefactos para Windows, macOS y Linux.

Antes de publicar una versión real conviene:

1. Cambiar el identificador `com.example.phpversiondetector` por el dominio inverso definitivo.
2. Configurar la firma de código para Windows y macOS.
3. Probar el instalador en una máquina limpia de cada sistema operativo.
4. Revisar las notas de seguridad de PHP y comprobar que la versión detectada coincide con la actualización aplicada.

## Estructura del proyecto

```text
index.html                 Interfaz de la aplicación
src/main.js                Presentación de resultados, sin HTML remoto
src/styles.css             Diseño visual
src-tauri/src/lib.rs       Núcleo de red, seguridad y detección
src-tauri/tauri.conf.json  Ventana, permisos y empaquetado
.github/workflows/         Verificación y compilación automática
```

## Tecnologías

- Tauri 2 para convertir la interfaz en aplicación de escritorio.
- Rust para la red, las validaciones y las reglas de seguridad.
- Reqwest con TLS de Rustls y raíces de confianza del sistema para las solicitudes HTTP.
- Vite y JavaScript sencillo para una interfaz rápida y legible.

## Limitaciones conocidas

- Puede no detectar PHP si el servidor elimina las cabeceras o si la página no deja señales públicas.
- Una CDN o balanceador puede responder por varios servidores distintos.
- Detectar una versión no demuestra por sí solo que el servidor sea vulnerable; la configuración, parches del proveedor y extensiones instaladas también importan.
- La aplicación evita redes privadas y locales deliberadamente. Para una auditoría interna, usa herramientas aprobadas por tu organización.

## Licencia

MIT. Consulta [LICENSE](LICENSE).
