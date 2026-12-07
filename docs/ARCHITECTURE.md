# Arquitectura

## Pipeline

```text
texto ─► lexer ─► parser ─► AST ─► sema ─► Program ─► query(rango) ─► eventos (IR) ─► audio / visuales
```

| Etapa | Módulo | Entrada → salida | Detecta |
| --- | --- | --- | --- |
| Lexer | `core/lexer.rs` | `&str` → líneas de tokens con posición | caracteres inválidos, comillas sin cerrar |
| Parser | `core/parser.rs` | tokens → AST | sintaxis, grupos sin cerrar, `*` mal aplicado |
| Análisis | `core/sema.rs` | AST → `Program` | pistas sin sonido, golpes en un synth, rangos |
| Patrones | `core/pattern.rs`, `core/program.rs` | `Program` + rango → `Vec<Event>` | nada: son funciones puras |
| Audio | `audio/engine.rs`, `audio/voice.rs`, `audio/decode.rs` | eventos → muestras | samples ilegibles o tramos fuera del archivo, dispositivo |

Todos los errores anteriores al audio llevan línea y columna, porque
`cicada check` es la primera interfaz del usuario.

## Patrones como consultas

Cada patrón se aplana una sola vez en *slots*: desplazamiento y duración
dentro de un ciclo, como fracciones exactas. Después, la pieza se consulta
por rangos:

```rust
program.query(from, to) // → eventos que empiezan en [from, to)
```

Consultar un rango da exactamente lo mismo que consultar sus partes y
concatenarlas (hay un test que lo comprueba). Por eso el mismo código sirve
para tres casos:

- **Render offline**: se consulta toda la pieza de una vez.
- **Tiempo real**: `play` y Studio también la consultan entera y renderizan
  antes de sonar; un minuto de música tarda menos de un segundo.
- **Recarga en caliente**: Studio renderiza la versión nueva en otro hilo y
  cambia el búfer sin mover la posición, así que el audio no se corta.

La aleatoriedad (`?`) es un hash de `(seed, pista, ciclo, paso)`, no un
generador secuencial, así que tampoco depende del orden de las consultas.
La capa no entra a propósito: añadir una pista a una sección no cambia el
azar de las demás.

## Samples

`audio/decode.rs` lee wav, mp3, flac, ogg y m4a con symphonia (Rust puro,
solo esos formatos) y lo deja en estéreo, o en mono si el archivo lo es, a la
frecuencia de la salida. Un tema entero decodificado ocupa decenas de megas
y Studio renderiza con cada cambio que se oye, así que lo leído se guarda en
memoria (los ocho últimos archivos) mientras no cambien su fecha ni su
tamaño. `check_samples` no decodifica: solo abre la cabecera, que basta para
saber si se puede leer y cuánto dura.

Un golpe de sample es una voz que lee un tramo del archivo a una velocidad:
`velocidad` × `bpm de la pieza / bpm del sample` × la nota, con
interpolación lineal. Un trozo es el mismo tramo partido en partes iguales.
Al entrar una voz de sample, las anteriores de su pista se apagan en 4 ms:
así trabaja un sampler, y un tema troceado no amontona voces. Un archivo
mono pasa por el mismo `pan` que los sintetizadores; uno estéreo conserva
su imagen y `pan` lo inclina.

## CICADA IR

`cicada ir pieza.cicada` la imprime en JSON. Es el contrato con cualquier
motor de salida:

```json
{
  "bpm": 200.0, "beats": 4, "seed": 2026,
  "length_cycles": 52, "seconds_per_cycle": 1.2,
  "tracks":   [{ "name": "kick", "sound": "kick" }],
  "sections": [{ "name": "drop", "kind": "drop", "start": 16, "length": 16, "energy": 1.0 }],
  "events":   [{ "start": [33, 2], "duration": [1, 16], "track": 0, "section": 2,
                 "type": "hit", "velocity": 1.0, "gain": 1.0, "dist": 0.9,
                 "src": { "line": 22, "col": 9, "len": 1 } }]
}
```

Los tiempos van en ciclos como `[numerador, denominador]`. Para pasarlos a
segundos se multiplican por `seconds_per_cycle`.

## Audio

```text
                        ┌── lpf/hpf ──┬─────────────► master ─► limitador ─► estéreo
eventos ─► voces ─pan──►┤ (por pista)  ├── envío ─► delay ──┤                   ├── WAV
                        └──────────────┴── envío ─► reverb ─┘                   └── Player (CPAL)
```

Los filtros y los envíos van en el bus de cada pista, no en cada voz: filtrar
golpe a golpe no tendría sentido musical, y una cola de delay por voz se
cortaría al apagarse la nota. Una pista sin efectos salta el bus y va directa
al master.

- La salida es **estéreo intercalado** (izquierda, derecha, izquierda…). Las
  voces son mono y se reparten con potencia constante según su `pan`.
- La pieza se renderiza entera antes de sonar: un minuto de música tarda menos
  de un segundo. El `Player` solo copia muestras al dispositivo, así que lo
  que suena es exactamente lo que se exporta. Además, pausar, saltar a otro
  momento y recargar en caliente son operaciones triviales.
- El `Player` acepta salidas en `f32`, `i16`, `u16` e `i32`. Nunca bloquea el
  hilo de audio: si la interfaz tiene el estado tomado, ese bloque suena en
  silencio.
- Cada evento arranca en su **muestra exacta** (hay un test para ello), no al
  principio del bloque.
- El ruido de snare y hat es un xorshift sembrado por evento, así que es
  determinista. La reverb, el delay y el limitador tampoco guardan estado
  entre renders.

### El master

El master no recorta: lleva un **limitador con escucha previa** de 4 ms, que
baja el volumen *antes* de que llegue el pico. Así la mezcla puede ir tan alta
como pide el género sin el chasquido de un recorte duro. Detrás queda un
recorte suave, como red de seguridad.

Mide el **pico real**, no el de las muestras. Entre dos muestras la onda pasa
por valores más altos que cualquiera de ellas, y es ahí donde recortan los
conversores y los codificadores con pérdida: una primera versión dejaba las
muestras en 0 dBFS pero el pico real llegaba a **+3,3 dBFS**, así que el
archivo distorsionaba en cuanto YouTube lo pasaba a AAC. El detector
interpola a 4x, como la norma BS.1770, y el techo queda en **-1 dBTP**.

La ganancia se calcula sobre el **mínimo deslizante** de la ventana, no sobre
el pico instantáneo: con el valor instantáneo, un pico de una sola muestra
apenas movía la ganancia y volvía a subir antes de que el pico saliera.

Esos 4 ms de escucha previa retrasarían todo el audio, así que `render`
descarta las primeras muestras: cada evento vuelve a caer en su muestra exacta
y el vídeo sigue cuadrando al frame (hay un test que lo comprueba).

El WAV se escribe con ruido de dispersión triangular al pasar a 16 bits, que
reparte el error de redondeo en vez de dejarlo pegado a la señal; sin él las
colas largas de reverb se apagan con un zumbido áspero.

La cola del render dura lo que suena: se recorta el silencio del final, pero
nunca por debajo de lo que declara `length`.

Los sonidos integrados están nivelados entre sí para que `gain 1` signifique
lo mismo en todos y el kick quede como el elemento más fuerte.

## Visuales

```text
Program + audio ─► Timeline ─► FrameState(t) ─► shader (wgpu) ─► overlay (CPU) ─► RGBA ─► FFmpeg ─► MP4
```

| Pieza | Módulo | Qué hace |
| --- | --- | --- |
| Línea de tiempo | `visual/timeline.rs` | Traduce la IR a señales continuas para cualquier `t`: impulsos por rol y por pista, energía suavizada, fondo y fundido, destellos, nivel del audio, pasos activos y lo que dibuja cada pista. Es pura y se testea sin GPU. |
| Cadenas | `visual/chain.rs` | Convierte cada `visual drop:` en una función WGSL, como Hydra con GLSL: las transformaciones de coordenadas al revés, la fuente y después color y mezclas. Los números fijos van escritos; patrones y pistas, en casillas que la línea de tiempo rellena en cada frame. El shader de cada pieza es el base más estas funciones, y se rehace solo si cambian. |
| Formas | `visual/look.rs` | Resuelve qué dibuja cada pista y qué fondo tiene cada sección: lo que diga `ver` y, donde no diga nada, lo que toca según el sonido. |
| GPU | `visual/gpu.rs`, `visual/shader.wgsl` | Tres pasadas a pantalla completa, sin ventana: la **escena** (fondo y formas, una vez por píxel, en `Rgba16Float` para no recortar el brillo), el **brillo** a un cuarto de resolución, y la **final** (cortes, aberración, resplandor, chispas, viñeta y tono). Después se copia a memoria. |
| Overlay | `visual/overlay.rs` | El código con resaltado de sintaxis y los pasos que suenan iluminados, el HUD, la cabecera de título y las palabras de `texto`. Se compone en CPU con `fontdue`. |
| Vídeo | `visual/video.rs` | Manda los frames por una tubería a FFmpeg (H.264 + AAC). |

Cada frame `f` se calcula en `t = f / fps` directamente a partir de la IR, así
que la sincronía es exacta por construcción y no hay estado acumulado. Las
visuales combinan tres capas:

| Capa | Fuente | Uso |
| --- | --- | --- |
| Impulsos | golpes de cada pista | lo que dibuja según `ver`: ondas, anillos, espirales, plasma y mandalas en el shader; zoom, cortes, chispas, caleidoscopio y líquido como efectos de toda la imagen; palabras en el overlay |
| Energía | `energy` de la sección y nivel RMS del audio (media de 0,3 s) | velocidad, intensidad y brillo general |
| Estructura | `ver` de la sección, o su `kind` | fondo con fundido de 0,4 s: el que diga `ver` o, si no, uno de la lista de su tipo elegido con la semilla de la pieza (`look.rs`); paleta de la pieza; cámara nueva cada 4 ciclos |

El rol de una pista sale de su sonido (`kick`, `snare`, `hat`, `synth`). Para
los samples se deduce del nombre de la pista.

Cada evento lleva la posición en el código del paso que lo generó (`src` en
la IR). Así el overlay ilumina exactamente el carácter que está sonando, y
el editor de Studio, igual.

### Fotosensibilidad

A 200 bpm, un pulso de luz en cada kick sería un estrobo de más de tres
destellos por segundo. Por eso:

- el kick se expresa en **movimiento** (zoom, geometría), no en brillo;
- el nivel del audio que modula el brillo se promedia en 0,3 s;
- los destellos explícitos (inicio de cada drop, kicks acentuados en secciones
  intensas) pasan por un limitador: nunca menos de 1/3 s entre dos. Hay un test
  que lo comprueba.

Midiendo la luminancia media de cada frame de `examples/hakken.mp4`, el peor
segundo tiene 2 transiciones grandes, por debajo del umbral de 3 de WCAG 2.3.1.
Es una aproximación: no sustituye a un analizador como PEAT y no evalúa la
regla específica de destellos rojos saturados.

## Rendimiento

Medido en un Intel i5-1135G7 con gráficos Iris Xe, sobre
`examples/album/01-ritual.cicada` (64 s, 6 pistas).

| Tarea | Antes | Ahora |
| --- | --- | --- |
| Render de audio | 2173 ms | **1146 ms** |
| Render de audio, pieza de solo kicks | 2231 ms | **839 ms** |
| Frames a 1080p60 con el código en pantalla | 34,5 fps | **80,4 fps** |
| Exportar el vídeo entero | 142 s | **104 s** |

Lo que había detrás:

- **Números subnormales.** Las envolventes, la reverb y el delay tienden a
  cero, y al cruzar el umbral de lo subnormal cada operación pasa a costar
  decenas de ciclos. Poner a cero por debajo de `1e-20` fue el mayor cambio
  de todos: un pasaje callado salía más caro de calcular que un drop.
- **Constantes recalculadas.** El coeficiente de cada filtro y el `tanh` de
  la distorsión salían por muestra, y son fijos.
- **El resto entero de los índices circulares.** Dos docenas de divisiones
  por muestra entre la reverb y el delay; una comparación hace lo mismo.
- **Efectos que nadie usa.** Si ninguna pista manda a la reverb, no se
  procesa.
- **Mezcla por filas y en punto fijo.** El texto sobre el vídeo se componía
  píxel a píxel, con cuatro comprobaciones de límites y aritmética en coma
  flotante por punto.
- **Ruido con `sin`.** El hash del shader usaba una transcendental, y `fbm`
  lo llama veinte veces por píxel.
- **Dibujar y codificar en paralelo.** Antes, la GPU esperaba a que FFmpeg
  tragara cada frame.

Cada fondo cuesta distinto. A 1080p con el código en pantalla, en el drop
de `examples/hakken.cicada`:

| Fondo | Una pasada | Tres pasadas |
| --- | --- | --- |
| `tunel` | 116 fps | 98 fps |
| `rejilla` | 109 fps | 107 fps |
| `rayos` | 55 fps | 97 fps |
| `niebla` | 48 fps | 87 fps |
| `fractal` | 82 fps | 97 fps |
| `hiperespacio` | 9,5 fps | 29 fps |
| `flor` | 49 fps | 78 fps |
| `portal` | 68 fps | 95 fps |

Con una sola pasada, la aberración cromática calculaba la escena tres veces
por píxel (seis durante un fundido). Al pintarla una vez y leerla después,
los fondos pesados ganan entre 1,4 y 3 veces; el más simple pierde un poco
por las pasadas extra. A partir de 60 fps exportar va más rápido que el
tiempo real.

Para repetir las medidas:

```sh
cargo test -p cicada-visual --release --test bench -- --ignored --nocapture
```

Para ver todos los fondos y formas de un vistazo, por ejemplo tras tocar el
shader: `cicada gallery pieza.cicada`.

## Repositorio

```text
cicada/
├── crates/
│   ├── cicada-core/    # lenguaje, patrones, visuales escritas (`ver`) e IR; solo depende de serde
│   ├── cicada-audio/   # voces, motor, WAV (hound), tiempo real (cpal, opcional)
│   ├── cicada-visual/  # línea de tiempo, formas, shader wgpu, overlay y vídeo
│   ├── cicada-cli/     # check · render · play · video · frame · gallery · ir
│   └── cicada-studio/  # app de escritorio (egui): editor, vista previa, temas, exportación
├── examples/           # música: hakken, first y un mini disco con su paleta
└── docs/
    ├── guias/          # ocho guías paso a paso, en Markdown
    ├── LANGUAGE.md     # referencia del lenguaje
    └── ARCHITECTURE.md # este documento
```

`cicada-core` no depende de audio, de E/S ni de ninguna UI. Así es fácil de
testear y se podrá compilar a WASM para un playground web.

## CICADA Studio

Es una app nativa en egui, en lugar de Tauri + React: así la vista previa usa
el mismo shader `wgpu` que el vídeo exportado, sin reescribir las visuales en
JavaScript, y todo cabe en un solo `.exe`.

```text
tecla ─► espera 250 ms ─► compile ─► errores en el editor
                              └─► render en otro hilo ─► Player.set_buffer (misma posición)
                                                        └─► Visualizer.load (misma GPU)
cada frame: t = Player.position() ─► FrameState ─► vista previa + pasos iluminados en el editor
```

Si el código nuevo tiene errores, sigue sonando la última versión válida.
Editar solo líneas `ver` no vuelve a renderizar el audio: `sounds_like`
compara lo que suena y deja fuera las visuales.

- **Módulos**: `app.rs` tiene el estado, la compilación y el bucle;
  `app/files.rs` los documentos y las pestañas, `app/session.rs` la sesión,
  `app/panels.rs` la barra, `app/windows.rs` las ventanas, `app/learn.rs`
  las guías, `app/importing.rs` el diálogo de importar, `app/linking.rs` el
  de traer un tema desde un enlace, `app/updates.rs` el aviso de versión
  nueva y `app/tracks.rs` las filas de pistas. Fuera de `app/`, lo que no
  dibuja: `import.rs` (tempo y la línea que se escribe), `link.rs`
  (yt-dlp), `update.rs` (GitHub), `gain.rs` (el `gain` que escribe un
  fader) y `guide.rs`.
- **Pestañas**: el documento activo vive en los campos de `Studio` y los
  demás esperan en `tabs`; cambiar es guardar uno y traer otro, así que el
  resto del código solo conoce «la pieza». Las pruebas de las guías son
  pestañas que no piden guardar y buscan sus samples en
  `Documentos\CICADA\guias`.
- **Guías**: `guide.rs` lee el Markdown de `docs/guias/`, incluido en el
  ejecutable. «Probar» abre el ejemplo en la pestaña de pruebas y lo hace
  sonar en cuanto compila (`autoplay`).
- **Importar**: el archivo se decodifica en otro hilo. «Escuchar tramo»
  cambia por un momento el búfer del reproductor por el del tramo (ya
  acelerado si se dio el tempo) y al terminar devuelve el de la pieza a su
  posición. Al aceptar, `import.rs` escribe la declaración y una línea que
  lo toca al final de la sección donde está la reproducción.
- **Instalador**: `installer/cicada.iss` (Inno Setup 6.7 o posterior),
  generado por `installer/build.ps1` con la versión de `Cargo.toml`. Instala
  por usuario en `%LOCALAPPDATA%\Programs\CICADA`, la misma carpeta del
  instalador anterior, y borra la entrada que aquel dejaba en Configuración
  → Aplicaciones. Su `AppId` no debe cambiar nunca: es lo que reconoce una
  instalación anterior para instalarse encima. Es una sola ventana (qué es
  CICADA, las opciones e Instalar) y el final, sin imágenes: el aspecto
  (título fino con una raya de color, colores de Studio, barra de título del
  color del fondo y sin icono) está en su `[Code]`, y vale también para el
  desinstalador.
- **Actualizaciones**: `update.rs` pide a la API de GitHub la última versión
  de `miguelacaceresrios/cicada`, en segundo plano al abrir. Si es más nueva y
  trae `cicada-setup-*.exe`, Studio lo ofrece; al aceptar, lo descarga a la
  carpeta temporal y lo lanza con `/SILENT /CLOSEAPPLICATIONS /update=1`, que
  cierra Studio, instala sin preguntas y lo vuelve a abrir. Lo que no se
  había guardado vuelve con la sesión. Sin conexión o sin versiones
  publicadas no dice nada.
- **Silenciar y solo**: el render de la vista previa quita las capas de las
  pistas que no se oyen (`jobs::render_preview`); las visuales y la
  exportación usan la pieza entera.
- **Repetir**: el reproductor recibe el tramo de la sección
  (`Player::set_loop`) y el hilo de audio vuelve a su principio sin perder
  ni una muestra. Ctrl+L repite la que suena.
- **Faders y medidores**: el fader no tiene estado propio; escribe el `gain`
  en la línea de la declaración (`gain::set_gain`) y la pieza se recompila
  como si se hubiera tecleado. La línea se fija al empezar a arrastrar, con
  el texto recién compilado. Los medidores salen del mismo render de la
  vista previa: `render_measured` guarda el pico de cada pista (lo que manda
  al master, con sus ecos) 50 veces por segundo, contra el limitador.
- **Tempo de un audio**: `import::detect_bpm` busca cada cuánto vuelven
  los aumentos de energía (autocorrelación) entre 70 y 180 bpm, y dobla el
  resultado cuando lo que encontró es el compás.
- **Disposición**: no usa los paneles de egui. `layout` reparte la ventana a
  mano, en mosaico con huecos de 12 px: barra de tres islas, editor a la
  izquierda y, a la derecha, visuales, secciones, *info* y pistas. Las
  piezas (ventana con título en el borde, isla, iconos, volumen) están en
  `studio/widgets.rs`, dibujadas con el `Painter`; los widgets de serie
  solo quedan en menús y diálogos. Nada se monta sobre nada en ventanas
  pequeñas: si las islas de la barra no caben, sus botones se quedan en el
  icono; las filas de pistas sueltan, por este orden, el mapa de secciones,
  el patrón y el fader; *info* suelta los colores del tema.
- **Fondo**: cada frame de la vista previa se reduce a 48×27 y se suaviza
  (`widgets::blurred`); estirado detrás de las ventanas, con un velo del
  color del tema, hace de fondo de escritorio.
- **Temas**: Noche, Lavanda, Rosa, Neón, Clásico, Ácido y Rotterdam, en
  `studio/theme.rs`. Cambian la interfaz y el resaltado del código; el vídeo
  no.
- **Lo que recuerda**: el tema, las guías terminadas, la ventana y el
  reparto entre editor y vista previa, con la persistencia de eframe en
  `%LOCALAPPDATA%\CICADA\studio.ron`. Las pestañas y lo que no se ha
  guardado van aparte, en `sesion.json` (`app/session.rs`): se escribe cada
  pocos segundos y al cerrar, así que cerrar Studio no pregunta y no pierde
  nada.
- **Primera vez**: abre `Documentos\CICADA\ejemplos\hakken.cicada`. Si
  falta, se crea desde una copia incluida en el ejecutable.

`CICADA_STUDIO_SCREENSHOT="captura.png@47"` abre la app, salta al segundo 47,
guarda una captura y cierra; así se generó `docs/studio.png` (con
`examples/hakken.cicada` en el segundo 24,5). Las capturas arrancan siempre
con el estado limpio, no tocan lo que Studio recuerda e ignoran el ratón,
para que no salgan ayudas emergentes;
`CICADA_STUDIO_TEMA="Lavanda"` elige el tema de la captura,
`CICADA_STUDIO_GUIA="8:4"` abre el paso 4 de la guía 8 (`todas`, el
catálogo), `CICADA_STUDIO_PROBAR=1` pulsa «probar» y
`CICADA_STUDIO_IMPORTAR="tema.mp3"` abre el diálogo de importar.

## Tests

| Qué | Dónde |
| --- | --- |
| Fracciones, notas, lexer y aplanado de patrones | tests unitarios en cada módulo |
| Lenguaje completo y errores con su posición | `core/tests/language.rs` |
| Paletas: rutas relativas, errores en su archivo, imports compartidos | `core/tests/imports.rs` |
| `ver`: formas, colores, prioridades y errores | `core/tests/visuals.rs` |
| Consulta por partes = consulta entera | `query_is_the_union_of_its_parts` |
| Mismo código ⇒ mismas muestras | `audio/tests/render.rs` |
| El pico real nunca pasa del techo | `master_never_exceeds_the_true_peak_ceiling` |
| La salida es estéreo y el `pan` la abre | `output_is_stereo` |
| El master nunca recorta, ni con todo a tope | `master_never_clips` |
| Filtros, delay y reverb cambian el sonido | `filters_and_sends_change_the_sound` |
| Eventos en su muestra exacta | `events_land_on_the_exact_sample` |
| Nunca más de 3 destellos por segundo | `flashes_never_exceed_three_per_second` |
| El ruido no depende de la frecuencia de muestreo | `noise_does_not_depend_on_the_sample_rate` |
| Añadir una pista no altera el azar de las demás | `randomness_ignores_the_other_tracks` |
| Una pieza imposible se rechaza, no revienta | `absurd_pieces_are_rejected_not_rendered` |
| Impulsos, fundidos, pasos activos y lo que dibuja cada pista | `visual/timeline.rs` |
| `visual drop:`: valores, prioridades y errores | `core/tests/chains.rs` |
| Samples: tramo, trozos, notas y errores | `core/tests/samples.rs` |
| Un trozo suena solo en su parte; `bpm` ajusta el tempo; un golpe corta al anterior | `audio/tests/samples.rs` |
| Importar: nombres de pista, la declaración y dónde va cada línea | `studio/import.rs` |
| El tempo sale de los golpes, también con un golpe fuerte y uno flojo | `the_tempo_comes_from_the_hits` |
| Versiones: comparar números y leer la respuesta de GitHub | `studio/update.rs` |
| Cada ejemplo de cada guía compila y tiene sus samples | `every_example_plays` |
| El shader compila sin GPU (naga), con cada fuente y cada paso | `every_source_and_step_compiles` |

El determinismo está garantizado en una misma plataforma. Entre sistemas
operativos, `sin`, `exp` y `tanh` de la librería estándar pueden diferir en
el último bit. Si hacen falta renders idénticos bit a bit entre máquinas, el
siguiente paso es usar implementaciones propias de esas funciones.
