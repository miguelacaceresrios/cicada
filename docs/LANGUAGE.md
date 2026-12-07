# Lenguaje CICADA 0.2

Este documento describe lo que el parser acepta hoy. Todo lo que no aparece
aquí queda fuera de la 0.2 a propósito.

```text
# Los comentarios empiezan con #
bpm 200
seed 2026

bass = synth saw gain 0.7 lpf 900  # declarar un sonido, con sus efectos
hat  x?x?x?x? gain 0.5             # fuera de secciones: suena en toda la pieza

intro 8:                           # sección de 8 ciclos
  energy 0.3
  kick x...x...x...x... dist 0.4

drop 16:
  energy 1
  kick X...x...X...x... dist 0.9
  bass C1 C1 G0 [C1 C2]
```

## Tiempo

- La unidad es el **ciclo**. Por defecto un ciclo es un compás de 4 beats
  (se cambia con `beats N`).
- Cada patrón **reparte sus pasos a lo largo de un ciclo**. `x.x.x.x.` tiene
  8 pasos de 1/8 de ciclo; `xxxx` tiene 4 pasos de 1/4.
- Internamente el tiempo es una **fracción exacta**, nunca un `f64`. Solo se
  convierte a muestras en el motor de audio.

## Tipos de línea

| Forma | Ejemplo | Qué es |
| --- | --- | --- |
| `ajuste valor` | `bpm 195` | Ajuste global |
| `dato "texto"` | `title "Rotterdam"` | Datos de la pieza |
| `import "archivo"` | `import "paleta.cicada"` | Trae los sonidos de otro archivo |
| `pista = sonido [mods]` | `bass = synth saw gain 0.8` | Declaración de sonido |
| `nombre ciclos:` | `drop 16:` | Sección; su cuerpo va indentado |
| `pista patrón [mods]` | `kick x.x.x.x. dist 0.7` | Patrón |
| `energy valor` | `energy 0.8` | Solo dentro de una sección |

El orden de las declaraciones no importa: se puede usar `bass` antes de
declararlo.

### Ajustes

| Ajuste | Valor | Por defecto |
| --- | --- | --- |
| `bpm` | entre 20 y 1000 | 120 |
| `beats` | beats por ciclo, entero de 1 a 32 | 4 |
| `seed` | entero ≥ 0 | 0 |
| `length` | duración en ciclos si no hay secciones | 8 |
| `master` | nivel de salida, entre 0 y 1 | 1 |

`master` se aplica **después** del limitador, así que escala el archivo
entero de forma predecible: `master 0.5` son 6 dB menos. Con 1 la pieza sale
a -1 dBTP, el techo de las plataformas; `master 0.55` la deja cerca de los
-14 LUFS a los que YouTube y Spotify normalizan.

No es el volumen de escucha de Studio, que solo afecta a los altavoces y no
toca lo que se exporta.

Una pieza no puede pasar de una hora. El límite existe porque un tempo muy
lento con muchos ciclos pide cientos de gigabytes al renderizar; es mejor
decirlo con un error que quedarse sin memoria.

### Datos de la pieza

`title` y `artist` no cambian el sonido: salen en la cabecera del vídeo y en
la barra inferior, que es lo que necesita una publicación en YouTube.

```text
title "Hakken Ritual"
artist "Isometrical"
```

### Importar una paleta

Un disco entero suele compartir el mismo bombo y el mismo bajo. En vez de
copiarlos en cada track, se ponen en un archivo aparte y se importan:

```text
# paleta.cicada — solo sonidos, ni un ajuste
golpe = kick  dist 0.85
sub   = synth sine gain 0.6 lpf 220
plomo = synth square hpf 450 delay 0.3
```

```text
# 01-ritual.cicada
import "paleta.cicada"
bpm 200

drop 16:
  golpe X...x...X...x...
  sub   C1 C1 G0 C1
```

Reglas:

- Una ruta es **relativa al archivo donde está escrita**. Eso vale para los
  `import` y para los `sample` de una paleta: un pack de sonidos en su propia
  carpeta funciona igual lo guardes donde lo guardes.
- Un archivo importado **solo puede declarar sonidos**. Un ajuste, una
  sección o un patrón dentro de él son un error, y el mensaje dice dónde
  está el problema y en qué archivo.
- Una paleta puede importar otra. Un círculo se detecta y se avisa.
- Si dos paletas importan la misma, sus sonidos entran una sola vez.
- Los errores dentro de una paleta se muestran con su archivo y su línea,
  no con los del track que la importa.
- Si el track declara un sonido que ya trae la paleta, es un choque de
  nombres y se avisa: no se sobrescribe en silencio.

La paleta por sí sola es una pieza válida, muda: se puede abrir y comprobar
como cualquier otra.

### Sonidos

| Sonido | Tipo de patrón | Descripción |
| --- | --- | --- |
| `kick [estilo]` | golpes | Dos barridos de pitch, chasquido de ataque y cuerpo. Sin estilo, el kick gabber |
| `snare [estilo]` | golpes | Tono corto con ruido filtrado |
| `hat [estilo]` | golpes | Ruido agudo con envolvente corta |
| `synth onda` | notas | Osciladores sin aliasing (PolyBLEP) con envolvente. Sin onda, `saw` |
| `sample "ruta.mp3"` | golpes, trozos o notas | Un audio (wav, mp3, flac, ogg o m4a), relativo al archivo `.cicada`. Ver [Samples](#samples) |

`kick`, `snare` y `hat` se pueden usar sin declararlos. Cualquier otro nombre
necesita su declaración.

**Estilos de los golpes**, detrás del sonido: `kick hardstyle`, `snare clap`.

| Sonido | Estilo | Cómo suena |
| --- | --- | --- |
| `kick` | `gabber` | El de siempre: golpe seco y grave, para distorsionar |
| `kick` | `hardstyle` | Cola larga y afinada, con saturación propia |
| `kick` | `frenchcore` | Muy corto y con mucho golpe, para 200 bpm o más |
| `kick` | `donk` | Agudo, corto y con rebote: el «donk» del hard bass |
| `kick` | `techno` | Redondo y limpio |
| `snare` | `clap` | Tres palmadas muy seguidas y una cola de sala |
| `snare` | `rim` | Un golpe agudo en el aro |
| `hat` | `open` | Abierto: más grave y se queda sonando |

**Ondas de `synth`**:

| Onda | Cómo suena |
| --- | --- |
| `saw` | Sierra: brillante, la base de casi todo |
| `square` | Cuadrada: hueca |
| `pulse` | Cuadrada estrecha: nasal |
| `sine` | Senoidal: el sub más limpio |
| `triangle` | Triangular: suave, entre `sine` y `square` |
| `noise` | Ruido: barridos, subidas y golpes de aire |
| `hoover` | El hoover de rave: cinco sierras desafinadas que caen en picado al empezar |
| `reese` | Dos sierras que se baten: el bajo grueso que se mueve |
| `acid` | Una 303: sierra con un filtro resonante que se abre en cada nota |

### Secciones

Las secciones se suceden en el orden en que se escriben, sin huecos. Los
patrones escritos fuera de cualquier sección suenan en todas. Si no hay
secciones, la pieza dura `length` ciclos.

El **tipo** de la sección se deduce de su nombre: `intro`, `build`, `drop`,
`break` y `outro` (también `drop2`, `drop_b`…). El tipo y la `energy` (de 0
a 1, por defecto 0.5) viajan en la IR para que las visuales sepan en qué
momento de la pieza están.

### Modificadores

Hay dos familias, y se distinguen por dónde pueden ir.

**De sonido**: valen tanto en la declaración de la pista (donde fijan el valor
por defecto) como en una línea de patrón (donde afectan solo a esa línea).

| Modificador | Rango | Por defecto | Efecto |
| --- | --- | --- | --- |
| `gain` | 0 a 4 | 1 | Volumen |
| `dist` | 0 a 1 | 0 | Saturación |
| `pan` | -1 a 1 | 0 | Posición estéreo: -1 izquierda, 1 derecha |
| `prob` | 0 a 1 | 0.5 | Probabilidad de los golpes `?` |

**De forma**: solo en la declaración. Dicen cómo es el sonido en sí.

| Modificador | Vale en | Rango | Efecto |
| --- | --- | --- | --- |
| `attack` | synth | 0 a 4 s | Lo que tarda la nota en llegar arriba |
| `decay` | synth, golpes | 0.005 a 4 s | En un synth, lo que tarda en bajar hasta `sustain`. En un golpe, lo que dura su cola |
| `sustain` | synth | 0 a 1 | El nivel mientras la nota sigue apretada. Con `decay` y sin `sustain`, 0: un pluck |
| `release` | synth | 0 a 4 s | Lo que tarda en apagarse al soltarla |
| `tune` | golpes | 20 a 2000 Hz | Afina el golpe: el grave del kick, el tono de la caja, el brillo del hat |
| `voices` | synth | 1 a 9 | Osciladores por nota: con varios, un supersaw |
| `detune` | synth | 0 a 1 | Cuánto se desafinan las voces entre sí; las de fuera, además, van a los lados |
| `glide` | synth | 0 a 1 s | Cada nota llega arrastrándose desde la anterior |
| `env` | synth con `lpf` | 0 a 1 | El `lpf` se abre al empezar cada nota y se cierra: el «uaa» del acid |

**De efectos**: solo en la declaración de la pista, porque actúan sobre la
suma de sus voces y no sobre un golpe suelto.

| Modificador | Rango | Efecto |
| --- | --- | --- |
| `lpf` | 20 a 20000 Hz | Paso bajo: quita agudos |
| `hpf` | 20 a 20000 Hz | Paso alto: quita graves y hace sitio al kick |
| `res` | 0 a 1 | Resonancia de `lpf` y `hpf`: un pico que chilla en el corte |
| `crush` | 0 a 1 | Lo rompe: menos bits y menos resolución. Con 1, destrozado |
| `fold` | 0 a 1 | Pliega la onda en vez de recortarla: otra distorsión, más metálica |
| `pump` | 0 a 1 | Se agacha con cada golpe del kick y vuelve antes del siguiente tiempo. Con 1 desaparece del todo en cada golpe |
| `chorus` | 0 a 1 | Una copia que se mueve unos milisegundos: más ancho y más gordo |
| `phaser` | 0 a 1 | Huecos que suben y bajan por el sonido |
| `chop` | 0 a 1 | Corta la pista en semicorcheas, como una puerta de trance |
| `width` | 0 a 2 | Anchura estéreo: 0 mono, 1 como está, 2 muy abierta |
| `delay` | 0 a 1 | Cuánto se manda a su eco ping-pong |
| `tiempo` | 0.0625 a 4 | Separación del eco, en tiempos: 0.75 es una corchea con puntillo. Por defecto, 3/16 de ciclo |
| `feedback` | 0 a 0.95 | Cuánto vuelve el eco sobre sí mismo: cuántas veces se repite |
| `reverb` | 0 a 1 | Cuánto se manda a su reverb |
| `sala` | 0 a 1 | Tamaño de la reverb: 0 un cuarto, 1 una nave |

**El orden importa**: los efectos suenan en el orden en que se escriben.
`fold 0.7 lpf 500` rompe y luego quita los agudos (queda oscuro); `lpf 500
fold 0.7` filtra y luego rompe (vuelve áspero). El delay y la reverb van
siempre al final, con lo que sale de la cadena, y cada pista tiene los
suyos: una puede tener un eco largo y otra una sala pequeña.

`pump` escucha al `kick` y a los samples cuyo nombre lleva «kick» o «bd»;
sin ninguno de ellos, no hace nada. Todas las pistas con `pump` respiran a la
vez. Con un sample, `dist`, `crush` y `pump` juntos dan el sonido sucio de un
tema que se derrite dentro del gabber.

```text
bass = synth saw lpf 900 gain 0.5
lead = synth square hpf 400 delay 0.3 reverb 0.2

drop 16:
  bass C1 C1 G0 C1 dist 0.3     # dist y pan sí valen aquí
  lead C4 G4 pan 0.4
```

Poner un efecto en una línea de patrón es un error, y el mensaje dice dónde
va:

```text
error: `reverb` se aplica a toda la pista, no a una línea
 --> track.cicada:5:12
  = ayuda: ponlo donde declaras el sonido, por ejemplo: `bass = synth saw reverb 0.5`
```

Todos los sonidos integrados están nivelados para que `gain 1` suene
parecido en todos, con el kick como elemento más fuerte. Un sample a `gain 1`
queda a la altura del kick: un tema importado se oye sin tener que subirlo.

## Patrones

| Símbolo | Significado |
| --- | --- |
| `x` | golpe (velocidad 0.8) |
| `X` | golpe acentuado (velocidad 1.0) |
| `?` | golpe con probabilidad `prob` |
| `.` o `~` | silencio |
| `C1`, `F#2`, `Bb0` | nota (`C4` = 60 en MIDI) |
| `0`, `1`, `2`… | trozo de un sample troceado |
| `[ … ]` | grupo: ocupa un paso y se subdivide por dentro |
| `a*n` | repite `a` n veces dentro de su paso |
| `< … >` | ocupa un paso, y en cada ciclo suena el siguiente elemento |

En los golpes cada carácter es un paso, así que `x.x.` son cuatro pasos. Las
notas y los trozos se separan con espacios (`0...` es el trozo 0 y tres
silencios). Un patrón no puede mezclar golpes y notas, ni trozos y notas.

```text
kick  x x x [x x]      # el último paso se divide en dos
hat   x*16             # 16 golpes por ciclo
bass  C1 ~ [C1 C2] G0
kick  [x.]*4           # * sobre varios pasos necesita un grupo
bass  <C1 G0>          # un ciclo C1, el siguiente G0
kick  <x... x.x.>      # cada palabra es un compás entero
tema  <0 1 2 3>        # un trozo por ciclo: el tema suena de corrido
```

Dentro de `< >` cada elemento es un compás entero: una palabra de golpes,
una nota, un trozo o un grupo `[ ]`. Empieza de nuevo con cada sección. Se
pueden anidar: `<a <b c>>` suena a, b, a, c.

## Samples

Un sample es un archivo de audio: un golpe grabado o un tema entero. Lee
wav, mp3, flac, ogg y m4a, en mono o en estéreo. En Studio, el botón
**importar** (o arrastrar el archivo a la ventana) deja elegir el tramo
escuchándolo, los trozos y el tempo; luego lo copia a `sonidos/`,
junto a la pieza, y escribe su declaración.

```text
tema = sample "sonidos/tema.mp3" desde 62.5 hasta 70 trozos 8 bpm 128

drop 16:
  kick X...x...X...x... dist 0.9
  tema 0 1 2 3 [4 4] 5 ~ 7
```

Qué parte suena y cómo, en la declaración:

| Modificador | Rango | Por defecto | Efecto |
| --- | --- | --- | --- |
| `desde` | 0 o más, en segundos | 0 | Dónde empieza el tramo |
| `hasta` | después de `desde` | el final | Dónde acaba |
| `trozos` | 1 a 64 | 1 | Parte el tramo en trozos iguales, del 0 al n-1 |
| `bpm` | 20 a 400 | — | El tempo original: el sample se acelera o se frena hasta el de la pieza |
| `velocidad` | 0.25 a 4 | 1 | Más rápido y más agudo, o al revés: 2 es una octava arriba y la mitad de largo |
| `ciclos` | 0.25 a 256 | — | El tramo dura exactamente tantos ciclos de la pieza. Manda sobre `bpm` |

**Un tema de corrido.** Un patrón dura un ciclo, así que `tema x` vuelve a
empezar el tramo en cada compás. Para que suene seguido, se trocea en un
trozo por compás y se recorren con `< >`; `ciclos` hace que cada trozo dure
justo un ciclo:

```text
tema = sample "sonidos/tema.m4a" desde 68.34 hasta 94.92 ciclos 16 trozos 16
tema <0 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15>
```

El importador lo escribe solo con la opción *por compás*. Los trozos
seguidos se funden entre sí sin bache.

Y en el patrón:

- `x`, `X`, `?` tocan el tramo entero.
- `0`, `1`, `2`… tocan un trozo. Hacen falta `trozos`; pedir uno que no
  existe es un error que dice cuántos hay.
- Una nota toca el tramo a otra altura: `C4` es la original, `C5` una octava
  más aguda y el doble de rápida.

**Cada golpe corta al anterior de su pista**, con un fundido de 4 ms, como
en un sampler: trocear un tema no amontona voces. Los bordes de un trozo
llevan el mismo fundido para que no chasqueen.

`check` avisa si el archivo no existe, si no se puede leer o si el tramo
empieza después de su final.

## Visuales

Cada pista se ve sin escribir nada: el motor visual elige según su sonido.

| Sonido | Dibuja |
| --- | --- |
| `kick` | `onda`: un anillo que se abre con cada golpe y empuja la cámara |
| `snare` | `corte`: bandas de la imagen que se desplazan |
| `hat` | `chispas` |
| `synth` grave (bajo C3) | `liquido`: la imagen ondula, más con cada nota |
| `synth` agudo | `caleidoscopio`, `espiral`, `mandala` o `plasma`, uno distinto para cada synth |

**Cada pieza se ve distinta.** De su `seed`, su título y los nombres de sus
pistas y secciones salen una paleta de tres colores de luz negra y un fondo
para cada sección, sin repetir mientras queden: la intro elige entre
`tunel`, `flor`, `niebla`, `aceite` e `hipnosis`; el build, entre `rejilla`,
`portal`, `tunel`, `cubos` e `hipnosis`; el drop, entre `rayos`, `fractal`,
`hiperespacio`, `portal`, `cubos` y `aceite`; el break, entre `niebla`,
`flor`, `aceite` e `hipnosis`. Cambiar la `seed` lo cambia todo; la misma
pieza se ve siempre igual.

**La imagen no se queda quieta.** Cada 4 ciclos la cámara cambia de ángulo,
de distancia y a veces de tono; en las secciones fuertes (`energy` 0.6 o
más) puede además plegarse en espejo. Los drops dejan estela aunque no
lleven `eco`.

Los fondos: `tunel`, `rejilla` (acelera hasta el final de la sección),
`rayos`, `niebla`, `fractal` (un conjunto de Julia que se transforma),
`hiperespacio` (un vuelo por una nebulosa fractal), `flor` (la flor de la
vida, también `geometria`), `portal` (un túnel cubierto de geometría
sagrada), `aceite` (manchas de aceite y tinta, como un light show), `cubos`
(un vuelo entre cubos de neón) e `hipnosis` (anillos que se interfieren).
Cada uno usa el color de la sección y otro que contrasta.

Con `ver` se decide a mano:

```text
ver kick  onda roja          # una pista, en toda la pieza
ver drop  rayos violeta      # todas las secciones que se llaman drop
ver tunel                    # el fondo de toda la pieza

drop2 16:
  ver tunel cian             # el fondo, solo en esta sección
  ver kick texto "GABBER"    # una pista, solo en esta sección
  kick X.x.X.x.X.x.X.[xx]
```

Varias líneas pueden ir juntas en un bloque `visual:`, sin repetir `ver`:

```text
visual:
  kick  onda roja
  bajo  liquido
  break niebla azul
```

| Para | Formas |
| --- | --- |
| Pistas | `onda`, `zoom`, `corte`, `chispas`, `anillo`, `caleidoscopio`, `liquido`, `espiral`, `plasma`, `mandala`, `texto "…"`, `nada` |
| Secciones | `tunel`, `rejilla`, `rayos`, `niebla`, `fractal`, `hiperespacio`, `flor`, `portal`, `aceite`, `cubos`, `hipnosis`, `nada` |

El color es opcional: `rojo`, `naranja`, `amarillo`, `verde`, `cian`, `azul`,
`violeta`, `rosa` o `blanco`. Concuerda como en español (`onda roja`,
`rayos rojos`) y `túnel` vale con o sin tilde. Sin color, la pista usa el de
la paleta de la pieza.

Si hay varias líneas para lo mismo, gana la más concreta: lo que dice una
sección de sí misma, después lo que se dice de su nombre y por último el
fondo de toda la pieza. `ver` no cambia el sonido: editar visuales no obliga
a renderizar el audio otra vez.

## Cadenas de visuales

Para ir más allá de las formas hechas, un fondo se puede armar paso a paso,
como en Hydra (lo que usa Strudel): una **fuente** en la primera línea y,
debajo, lo que le pasa, un paso por línea.

```text
visual drop:
  rayas 20                # fuente
  caleido [4 6 8 12]      # un valor por paso del ciclo
  gira kick*0.1 0.05      # salta con el kick y gira despacio
  ondula ruido 0.2        # otra fuente deforma la imagen
  color violeta
  eco 0.9 0.02            # estelas
```

`visual drop:` vale para todas las secciones que se llaman `drop`, y
`visual todo:` para toda la pieza. Una cadena hace de fondo: las formas de
las pistas (`ver kick onda`) siguen dibujándose encima.

### Valores

Cada número de un paso puede ser:

| Valor | Ejemplo | Qué hace |
| --- | --- | --- |
| Un número | `caleido 6` | Fijo |
| Un patrón | `caleido [4 6 8 12]` | Reparte el ciclo en pasos, como un patrón de notas, y toma el valor del paso en que va |
| Una pista | `gira kick*0.1` | Lo que pega la pista ahora, de 0 a 1, por el factor (sin factor, por 1) |

Lo que no se escribe toma su valor por defecto. Las pistas mueven la imagen;
no la convierten en un medidor del sonido.

### Pasos

| Paso | Valores (por defecto) | Qué hace |
| --- | --- | --- |
| `rayas` | frecuencia (20), velocidad (0.1) | Fuente: rayas de colores que se desplazan |
| `ruido` | escala (4), velocidad (0.2) | Fuente: ruido suave en grises |
| `celdas` | escala (5), velocidad (0.3) | Fuente: celdas que respiran |
| `forma` | lados (3), tamaño (0.3) | Fuente: un polígono relleno |
| `degradado` | velocidad (0.1) | Fuente: un degradado de color |
| `tunel`, `portal`, `flor`… | — | Fuente: cualquier fondo de `ver` |
| `gira` | vueltas (0), velocidad (0.05) | Gira la imagen; la velocidad es en vueltas por segundo |
| `zoom` | cantidad (0.5) | Acerca: 1 es el doble |
| `repite` | x (3), y (3) | Repite la imagen en mosaico |
| `caleido` | lados (6) | Caleidoscopio de tantos espejos |
| `pixel` | tamaño (40) | Pixela: tantos bloques de alto |
| `desliza` | x (0.05), y (0) | Desplaza la imagen, por segundo |
| `ondula` | fuente, cantidad (0.1) | Otra fuente deforma la imagen |
| `color` | nombre, o rojo, verde y azul (1, 1, 1) | Tiñe: `color violeta`, `color 1 0.5 0` |
| `tono` | cantidad (0.1) | Gira los colores, en vueltas; sobre grises no cambia nada |
| `satura` | cantidad (2) | Más o menos color; 0 es blanco y negro |
| `contraste` | cantidad (1.5) | Separa claros de oscuros |
| `brillo` | cantidad (0.2) | Suma luz |
| `invierte` | — | Negativo |
| `suma` | fuente, cantidad (0.5) | Suma otra fuente |
| `mezcla` | fuente, cantidad (0.5) | Funde con otra fuente |
| `multiplica` | fuente, cantidad (1) | Multiplica por otra fuente |
| `diferencia` | fuente, cantidad (1) | La diferencia con otra fuente |
| `eco` | cantidad (0.9), zoom (0.02), giro (0) | Estelas: el frame anterior, acercado y girado, se queda debajo |

Los pasos que mueven la imagen (`gira`, `zoom`, `repite`, `caleido`,
`pixel`, `desliza`, `ondula`) actúan sobre todo lo que dibuja la cadena; los
de color y mezcla, en el orden en que se escriben. La fuente que acompaña a
`ondula` o a una mezcla usa sus valores por defecto.

### Eco y determinismo

El eco es lo único que depende del frame anterior. Al exportar, los frames
van seguidos desde el principio, así que el vídeo siempre sale igual. Al
saltar a un momento (en Studio, con `cicada frame` o en la galería) se pinta
antes el segundo previo, para que lo que se ve coincida con el vídeo.

### Prioridad

Si varias líneas le ponen fondo a la misma sección, gana la más concreta:
lo que la sección dice de sí misma con `ver`, después `visual drop:`,
`ver drop …`, `visual todo:` y por último `ver …` para toda la pieza.

## Aleatoriedad determinista

Cada `?` se decide con un hash, no con un generador secuencial:

```text
hash(seed, pista, ciclo, paso) → [0, 1)
```

Por eso empezar a reproducir desde el ciclo 40, renderizar offline o recargar
en vivo dan exactamente el mismo resultado.

## Errores

`cicada check` señala el problema con línea, columna y una ayuda:

```text
error: `z` no es válido en un patrón
 --> track.cicada:3:8
  |
3 | kick x.z.
  |        ^
  = ayuda: golpes: x X ? .  ·  notas: C1 F#2 Bb0  ·  silencio: ~
```

## Pendiente

- Transformaciones: `rev`, `fast`, `slow`, `every`, `euclid(3,8)`
- Automatización de parámetros dentro de una sección
- Más efectos: bitcrush, chorus, filtro con resonancia
