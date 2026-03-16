# ytdui

[English](https://github.com/pokoblin/ytdui/blob/main/README.md) | [简体中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_CN.md) | [繁體中文](https://github.com/pokoblin/ytdui/blob/main/README_ZH_TW.md) | [日本語](https://github.com/pokoblin/ytdui/blob/main/README_JA.md) | [한국어](https://github.com/pokoblin/ytdui/blob/main/README_KO.md) | Español

Este software se desarrolla con un enfoque de Vibe Coding impulsado por IA y está construido sobre los siguientes proyectos de código abierto:

- [Rust](https://rust-lang.org/)
- [Tauri](https://github.com/tauri-apps/tauri)
- [yt-dlp](https://github.com/yt-dlp/yt-dlp)
- [ffmpeg](https://github.com/FFmpeg/FFmpeg)

## Funciones

- Descarga de video y audio.
- Entrada por lotes de URL y descarga de listas de reproducción de YouTube (una lista por envío).
- Descargas en paralelo para mejorar el rendimiento.
- Calidad de video predeterminada configurable (Best / 8K / 4K / 1080p / 720p).
- Descarga de subtítulos e inserción de subtítulos suaves.
- Descarga e inserción de múltiples pistas de audio.
- Inserta automáticamente metadatos en archivos de audio cuando están disponibles (portada, título, artista, álbum).
- Conversión opcional a MP3 en modo audio, siguiendo la tasa de bits original cuando sea posible.
- Si la conversión a MP3 está desactivada, descarga M4A en la mejor calidad posible o, si no existe, el mejor formato de audio disponible.
- Crea automáticamente una subcarpeta para los elementos de la lista de reproducción.
- Plantillas de nombre de archivo personalizables con soporte de tokens.
- Admite entrada de Cookies para escenarios con inicio de sesión obligatorio o validación anti-bot.
- Admite configuración de proxy (HTTP / HTTPS / SOCKS5 / SOCKS5H).
- Permite copiar los registros de tareas fallidas para depuración.
- Admite modos de apariencia (Auto / Light / Dark).
- Interfaz multilingüe.
- Compatible con macOS y Windows.

## Capturas de pantalla

<p align="center">
  <img src="screenshots/01.png" alt="screenshot 01" width="49%" />
  <img src="screenshots/02.png" alt="screenshot 02" width="49%" />
</p>

## Descarga

> [!IMPORTANT]
> La primera vez que arrastres `ytdui.app` a la carpeta Applications en macOS, debes eliminar el atributo de cuarentena antes de abrirlo y usarlo normalmente:
> `xattr -rd com.apple.quarantine /Applications/ytdui.app`

### 👉 [Descargar la última versión](https://github.com/pokoblin/ytdui/releases/latest)

## Aviso legal

### 1. Información general

**ytdui** (en adelante, "el Software") es una interfaz gráfica de usuario (GUI) de código abierto diseñada para facilitar el uso de herramientas técnicas como `yt-dlp` y `ffmpeg`. El Software se proporciona "tal cual", sin garantía de ningún tipo.

### 2. Finalidad de uso

El Software está destinado **únicamente a fines personales, educativos y de archivo**. El desarrollador no fomenta, aprueba ni respalda ninguna descarga, distribución o uso comercial no autorizado de contenido protegido por derechos de autor.

### 3. Cumplimiento de términos de servicio

Al usar el Software, reconoces que es tu exclusiva responsabilidad cumplir con:

- Los Términos de Servicio de YouTube (Google LLC).
- Las leyes y normativas de derechos de autor vigentes en tu jurisdicción local.
- Los términos de licencia de cualquier contenido de terceros.

### 4. No elusión de DRM

El Software actúa como una capa técnica y **no** elude, descifra ni evita ningún sistema de gestión de derechos digitales (DRM) ni ninguna medida de protección técnica. Solo facilita la descarga de contenido técnicamente accesible a través de las bibliotecas de código abierto subyacentes (`yt-dlp`).

### 5. Sin afiliación

**ytdui** es un proyecto independiente. NO está afiliado, autorizado, mantenido, patrocinado ni avalado por YouTube, Google LLC ni ninguna de sus filiales. Todas las marcas, marcas de servicio y nombres comerciales pertenecen a sus respectivos propietarios.

### 6. Limitación de responsabilidad

En ningún caso el desarrollador será responsable de daños directos, indirectos, incidentales o consecuentes derivados del uso o de la imposibilidad de uso del Software, ni de problemas legales derivados de las actividades del usuario.

## License

MIT License
