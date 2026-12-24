# Cambios

Los cambios visibles para quien usa CICADA. Lo nuevo va en *Sin publicar*
hasta que sale una versión.

## Sin publicar

## 0.4.1 · 2026-12-24

### Añadido

- **Barra de avance** en el transporte, partida en las secciones de la
  pieza: haz clic o arrastra para saltar a cualquier punto.
- **Botón de repetir** junto al tiempo: repite la sección que suena, igual
  que Ctrl+L. Si saltas fuera de ella, deja de repetir.

### Cambiado

- **Noche vuelve a ser transparente**, con la visual difuminada detrás de
  las ventanas, como antes de la 0.4.0. Alto contraste, también.
- **Lana de verdad en los demás temas**: punto de jersey más suave, con un
  dibujo distinto en cada uno (rombos, zigzag, copos, rayas, cuadros…).
- Los puntos del compás y la duración se ven mejor.

## 0.4.0 · 2026-12-24

### Añadido

- **Tema Fieltro**: el primero claro, turquesa con parches coral, mostaza y
  crema, como la web.

### Cambiado

- **Fondo de lana**: cada tema tiene su propio punto de tejido detrás de las
  ventanas. Alto contraste sigue liso.
- Las ventanas tapan más el fondo, para que se lea mejor.
- **Icono nuevo**: la cara de la cigarra, más grande y clara en los tamaños
  pequeños.

## 0.3.0 · 2026-12-12

### Añadido

- **Qué hay de nuevo**: la primera vez que abres una versión nueva, Studio
  te enseña lo que trae. Y al ofrecerte actualizar, ves las novedades de
  verdad, sacadas de esta misma lista.
- **Autocompletado** en el editor: al escribir dos letras salen las
  palabras del lenguaje y los nombres de tus pistas. ↑ ↓ eligen, Tab o
  Intro la ponen, Esc cierra. De la elegida, una línea de para qué sirve.
- **Plantillas**: «archivo → Nueva desde plantilla» empieza una pieza de
  gabber, hakken, hardstyle o frenchcore, con su tempo, su kick y sus
  secciones.
- **Biblioteca de sonidos** («importar → Biblioteca de sonidos…»): kicks,
  claps, bajos y leads listos. «probar» lo hace sonar aparte y «añadir» lo
  declara en tu pieza, sin pisar ningún nombre.
- **Versiones anteriores** («archivo → Versiones anteriores…»): una copia
  al abrir, al guardar y cada 5 minutos mientras editas. Vuelves a
  cualquiera con un clic, y lo de ahora queda guardado por si acaso.
- **Exportar para redes**: vídeo apaisado (YouTube), vertical (TikTok,
  Reels, Shorts) o cuadrado (Instagram), con el código en pantalla o sin
  él. En vertical, el código y los datos se recolocan para que se lean.
- **Ctrl+P**: busca cualquier cosa que haga Studio escribiendo un trozo de
  su nombre («exp vert» → exportar vídeo vertical).
- **Accesibilidad**, en «tema»: el tamaño de toda la interfaz (90 % a
  130 %), un tema de **alto contraste** y **visuales calmados** (sin
  destellos ni cortes en la vista previa).
- **Copiar informe** («archivo → Copiar informe»): la versión, el equipo y
  los últimos errores, listos para pegar si algo falla. No se envía nada.

### Cambiado

- Si Studio se cierra por un fallo, al abrirlo te lo dice, tu sesión
  vuelve tal cual y el informe incluye qué pasó.
- Un fallo dentro de un render ya no cierra Studio: lo que sonaba sigue
  sonando y ves un aviso.
- Exportar escribe primero en un archivo aparte y solo al terminar ocupa
  su sitio: si algo falla a medias, el WAV o el vídeo que ya tenías sigue
  intacto.
- En equipos con poca gráfica, la vista previa pasa sola a un modo ligero
  para que todo vaya fluido. El vídeo exportado sale igual.
- yt-dlp se comprueba con la huella que publica, se renueva cada mes y se
  ejecuta sin leer configuraciones del equipo: solo baja audio.
- Los programas instalados ocupan un 10 % menos.

## 0.2.0 · 2026-12-12

### Añadido

- **Actualizar sin esperar**: cuando hay una versión nueva, Studio la
  descarga sola en segundo plano y la barra ofrece **reiniciar y
  actualizar**: un clic y listo. Si la conexión se corta, la descarga sigue
  donde iba, y antes de instalar se comprueba la huella SHA-256 del
  instalador.
- **Visuales que cambian de verdad**: cada pieza saca de su `seed`, su
  título y sus nombres una paleta propia y un fondo distinto para cada
  sección, sin repetir. Cada 4 ciclos la cámara gira, se acerca o se aleja,
  cambia de tono y, en las secciones fuertes, se pliega en espejo. Los
  drops dejan estela. El bajo ya no derrite la imagen sin parar: ondula con
  cada nota.
- **Tres fondos nuevos**: `aceite` (manchas de aceite y tinta, como un
  light show), `cubos` (un vuelo entre cubos de neón) e `hipnosis` (anillos
  que se interfieren).
- **Faders por pista** en Studio: arrastrarlo cambia el `gain` de la pista
  en el código (doble clic lo deja en 1). Debajo, un medidor de cuánto suena
  cada una; en rojo, lo que hace apretar al limitador.
- **Clic en una pista** lleva el editor a la línea donde se declara (o abre
  la paleta donde está).
- **Ctrl+L** repite la sección que suena, o deja de repetir.
- **`< >`**: en cada ciclo suena el siguiente elemento (`bass <C1 G0>`,
  `tema <0 1 2 3>`). Con **`ciclos`** en un sample, el tramo dura justo
  tantos ciclos: un tema importado suena de corrido, compás a compás.
- **Importador**: clic en la onda para escuchar desde ahí, espacio para
  parar, y la opción *por compás* que escribe el tema de corrido.
- Los trozos seguidos de un sample se funden sin bache entre ellos.
- **Diseño de sonido**: estilos de golpe (`kick hardstyle`, `frenchcore`,
  `donk`, `techno`; `snare clap`, `rim`; `hat open`); ondas nuevas
  (`triangle`, `pulse`, `noise`, `hoover`, `reese`, `acid`); forma de cada
  sonido con `attack`, `decay`, `sustain`, `release`, `tune`, `voices`,
  `detune`, `glide` y `env`.
- **Efectos nuevos**: `res`, `fold`, `chorus`, `phaser`, `chop` y `width`.
  Cada pista tiene su propio delay (`tiempo`, `feedback`) y su propia
  reverb (`sala`), y los efectos suenan en el orden en que se escriben.
- Guía nueva, *Diseño de sonido*, y ejemplos `hardstyle`, `acid` y un
  `hardbass` rehecho con donk, reese y supersaw.
- **Studio más cuidado**: los textos en Inter y el código en JetBrains
  Mono; más interlineado en el editor y en las guías; filas de pistas más
  holgadas; botones rectangulares con una línea de color al pasar.
- **Instalador en oscuro**, con bienvenida, imagen nueva y textos en tuteo.
- **Cerrar Studio no pierde nada**: las pestañas y lo que no se ha guardado
  quedan en una sesión de recuperación y vuelven tal cual al abrir, con su
  ● de «sin guardar». Cerrar la ventana ya no pregunta; cerrar una pestaña
  sí.
- **Instalar y actualizar sin cerrar a mano**: `install.cmd` y el botón
  *actualizar* cierran Studio solos y lo vuelven a abrir donde estaba.
- **Importar desde un enlace**: *importar → Desde un enlace…*, pegas un
  enlace de YouTube, SoundCloud o Bandcamp y Studio baja solo el audio y lo
  abre en el importador para elegir el trozo. Usa yt-dlp, que Studio baja
  la primera vez a `%LOCALAPPDATA%\CICADA\bin`; con FFmpeg lo pasa a mp3, y
  sin él pide m4a.
- **Visuales escritas en el código** con `ver`: en cualquier parte del
  archivo (`ver kick onda roja`, `ver drop portal`), dentro de una sección
  (`ver tunel cian`) o juntas en un bloque `visual:`. Sin escribir nada, cada
  pista se ve según su sonido.
- **Formas para las pistas**: `onda`, `zoom`, `corte`, `chispas`, `anillo`,
  `caleidoscopio`, `liquido`, `espiral`, `plasma`, `mandala`, `texto "…"` y
  `nada`, con color opcional que concuerda como en español (`onda roja`,
  `rayos rojos`).
- **Fondos psytrance**: `fractal`, `hiperespacio`, `flor` y `portal`, además
  de `tunel`, `rejilla`, `rayos`, `niebla` y `nada`.
- **Studio rediseñado** como un escritorio en mosaico: ventanas flotantes
  con el título en el borde, una barra de tres islas (menús, transporte y
  tempo, volumen y tema) y, detrás, la vista previa desenfocada, que cambia
  de color con la música. Iconos propios, dibujados a trazos.
- **Studio**: temas a elegir (Noche, Lavanda, Rosa, Neón, Clásico, Ácido,
  Rotterdam); el botón de reproducir late con el kick; `Ctrl+N` para una
  pieza nueva.
- **Pistas con su patrón**: cada pista dibuja lo que toca en la sección de
  ahora, como un secuenciador, y enciende el paso que suena; a la derecha,
  un punto por sección donde entra.
- **Ventana *info***: título, tempo, compás, ciclo, duración, sección y
  energía de la pieza, a la manera de los `fetch` de terminal.
- **Avisos flotantes** arriba a la derecha, también para el progreso de la
  exportación.
- **Volumen**: un clic en el altavoz silencia; la rueda del ratón lo sube y
  lo baja.
- **Studio recuerda** la última pieza, el tema, la ventana y el reparto
  entre editor y vista previa.
- **Guía 06 · Visuales**.
- **Instalación**: CICADA aparece en *Configuración → Aplicaciones* y se
  desinstala desde ahí; `uninstall.cmd` para desinstalar con doble clic; el
  instalador espera a que se cierre Studio, resume lo instalado y abre
  Studio al terminar.
- `CHANGELOG.md` y un índice de la documentación en `docs/README.md`.
- **Cadenas de visuales** (`visual drop:`), a la manera de Hydra/Strudel: una
  fuente (`rayas`, `ruido`, `celdas`, `forma`, `degradado` o cualquier fondo)
  y, línea a línea, `gira`, `zoom`, `repite`, `caleido`, `pixel`, `desliza`,
  `ondula`, `color`, `tono`, `satura`, `contraste`, `brillo`, `invierte`,
  `suma`, `mezcla`, `multiplica`, `diferencia` y `eco`. Cada valor puede ser
  un número, un patrón `[4 6 8]` o una pista (`kick*0.2`).
- **Guía 07 · Cadenas**.
- **Samples sobre temas**: `sample` lee wav, mp3, flac, ogg y m4a, en
  estéreo. `desde` y `hasta` eligen el tramo, `trozos 8` lo parte y los
  números del patrón (`tema 0 1 2 3`) tocan cada trozo; `bpm 128` lo
  acelera hasta el tempo de la pieza y `velocidad` lo cambia a mano; una
  nota lo toca a otra altura. Cada golpe corta al anterior de su pista.
- **Importar en Studio**: un botón, o arrastrar el archivo a la ventana,
  abre un diálogo para elegir el tramo escuchándolo, los trozos y el tempo
  original. Al aceptar, el audio se copia a `sonidos/`, se declara y suena
  en la sección donde estabas.
- **Guía 08 · Samples**, con una melodía hecha con CICADA para practicar.
- **Pestañas** en Studio: tus piezas y las pruebas de las guías abiertas a
  la vez, recordadas para la próxima vez. `Ctrl+W` cierra y `Ctrl+Tab` pasa
  a la siguiente; solo se pregunta por guardar al cerrar.
- **Guías paso a paso**: un panel (`guías` o `F1`) con un texto corto, un
  ejemplo y un reto por paso. «Probar» hace sonar el ejemplo en una pestaña
  aparte, sin tocar tu pieza, y «volver a…» te devuelve a ella. Las guías
  pasan a ser Markdown y se leen igual de bien fuera de Studio.
- **`crush` y `pump`**, efectos de pista: `crush` rompe el sonido (menos
  bits y menos resolución) y `pump` lo agacha con cada golpe del kick. Con
  un sample y `dist`, el tema se derrite dentro del gabber.
- **Instalador clásico** (`cicada-setup-<versión>.exe`, con Inno Setup):
  asistente en español, sin permisos de administrador, accesos directos,
  CLI en el PATH y archivos `.cicada` como opciones, y desinstalador en
  Configuración → Aplicaciones. Sustituye al instalador por script, que
  ahora solo compila y lanza este.
- **Actualizaciones**: Studio mira al abrirse si hay una versión nueva en
  GitHub; con un clic la descarga, se cierra, se actualiza y vuelve a
  abrirse. También en *archivo → Buscar actualizaciones*.
- **Silenciar y solo**: botones **M** y **S** en cada pista. Solo cambian lo
  que se oye en Studio; lo que se exporta sale entero.
- **Repetir una sección**: el botón ↻ sobre una sección de la línea de
  tiempo la repite, sin cortes, hasta quitarlo o saltar fuera de ella.
- **Importar temas largos**: zoom con la rueda sobre el audio, «ajustar a
  tiempos» para que el tramo mida tiempos enteros (con la cuadrícula
  dibujada) y «detectar» para calcular el tempo del tema.
- **Ejemplo de hard bass** (`examples/hardbass.cicada`).
- **Logo nuevo**: la cigarra, en el icono de Studio, del ejecutable y del
  README.
- **Diálogos** con el mismo aspecto que el resto, y los avisos se quitan con
  un clic.
- **Resplandor**: lo que brilla mucho en las visuales tiene halo de neón.
- **`cicada gallery`** (o `cicada galeria`): todos los fondos y formas sobre
  tu pieza, en una sola imagen con sus nombres.

### Cambiado

- **El instalador es una sola ventana**: qué es CICADA, las opciones e
  Instalar, y al final «CICADA está instalado». Sin imágenes ni la cigarra:
  texto sobre el fondo de Studio, con sus colores, también en la barra de
  título y en el desinstalador. Ya no pregunta la carpeta (siempre la tuya
  de programas) ni enseña un resumen antes de instalar, y todos sus textos
  hablan de tú. Hace falta Inno Setup 6.7 para generarlo.
- Los samples suenan 6 dB más fuertes: un tema importado a `gain 1` queda a
  la altura del kick, no por debajo.
- **La primera vez Studio abre *Hakken Ritual***, una canción entera, en vez
  del tutorial.
- **Ejemplos y guías separados**: `examples/` solo tiene música
  (`hakken.cicada`, `first.cicada` y el disco de `album/`); las guías pasan a
  `docs/guias/`. En `Documentos\CICADA` tus piezas van sueltas, los ejemplos
  en `ejemplos\` y las guías en `guias\`.
- **Una pieza nueva** arranca con intro, build y drop en vez de un kick y un
  hat sueltos, y no se marca como *sin guardar* hasta que se edita.
- **Interfaz de Studio** con la tipografía del vídeo, líneas largas partidas
  sin desalinear los números y lista de pistas sin repeticiones.
- **Los avisos** se van solos; los errores se quedan.
- **Resaltado** de `title`, `artist`, `import`, `pan`, `lpf`, `hpf`, `delay`,
  `reverb`, `master`, `ver` y `visual`, también en el código del vídeo.
- **Versión** unificada en 0.2.
- **Visuales más rápidas**: la escena se pinta una vez por píxel en vez de
  tres. `hiperespacio` pasa de 9,5 a 29 fps a 1080p, y `rayos`, `niebla` y
  `flor` van entre 1,6 y 1,8 veces más rápido.

### Arreglado

- En ventanas estrechas, la barra de arriba ya no se monta sobre el
  transporte: los botones se quedan en su icono. Las filas de pistas sueltan
  lo que no cabe en vez de salirse del panel.
- Los errores con una ayuda larga se leen enteros, sin cortarse abajo.
- El panel de info ya no se monta sobre los colores cuando falta altura.
- La ayuda de «se esperaba un modificador» sale de las mismas listas que
  acepta el lenguaje; le faltaba `ciclos`.
- Al pasar por el fader de una pista de paleta salían dos ayudas a la vez.
- Una paleta que importa otra la busca junto a sí misma, no junto al track.
- Los samples de una paleta se buscan junto a la paleta.
- Los errores dentro de una paleta (un valor fuera de rango, un sample que
  falta) señalan la paleta, no una línea cualquiera del track.
- Dos paletas que importan una tercera ya no chocan consigo mismas.
- Con Documentos en OneDrive, Studio y el instalador usan la misma carpeta.
- `render` y `play` avisan de un sample que falta igual que `check`.

### Quitado

- La etiqueta de la sección sobre la vista previa, que parecía un botón y no
  hacía nada.
