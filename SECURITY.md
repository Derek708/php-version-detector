# Seguridad

## Alcance

PHP Version Detector procesa URL públicas introducidas por la persona usuaria. Su núcleo bloquea destinos de red local y privada, valida cada redirección y limita las respuestas para reducir riesgos de SSRF y consumo de recursos.

La herramienta no está diseñada para analizar intranets, `localhost`, direcciones IP privadas ni servicios de metadatos en la nube. Ese bloqueo es intencional y no debe desactivarse para una publicación general.

## Informar de un problema

Si detectas un fallo de seguridad, no abras un issue público con detalles explotables. Contacta de forma privada con la persona mantenedora del repositorio e incluye:

- Una descripción breve del impacto.
- Pasos reproducibles y seguros.
- La versión de la aplicación y el sistema operativo.
- Una propuesta de corrección si la tienes.

La persona mantenedora debería confirmar la recepción, investigar el informe y publicar una corrección antes de revelar detalles técnicos.

## Principios de mantenimiento

- Mantener Rust, Tauri y Reqwest actualizados.
- No desactivar la verificación de certificados TLS.
- Revisar cualquier cambio que afecte a DNS, redirecciones, proxies o límites de contenido.
- Firmar los paquetes publicados y verificar sus hashes cuando se distribuyan versiones oficiales.
