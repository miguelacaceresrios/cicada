<p align="center"><img src="docs/banner.png" alt="CICADA · Música electrónica escrita como código"></p>

<p align="center">
  <a href="https://github.com/miguelacaceresrios/cicada/releases/latest"><b>Descargar para Windows</b></a>
  ·
  <a href="docs/guias/01-primeros-pasos.md">Primeros pasos</a>
  ·
  <a href="docs/LANGUAGE.md">El lenguaje</a>
</p>

---

**CICADA** es un estudio para hacer música electrónica dura y rápida
(hakken, gabber, hardcore) escribiendo, sin pelearte con un piano roll.
Escribes el ritmo como texto, le das al play y suena. Cuando el tema está
listo, lo exportas en **WAV** o en **vídeo MP4 con visuales psicodélicas**
que se mueven al ritmo exacto de cada golpe.

```text
bpm 200

bass = synth saw lpf 900
lead = synth square delay 0.3

drop 16:
  energy 1
  kick  X...x...X...x... dist 0.9
  snare ....x.......x...
  bass  C1 C1 G0 [C1 C2]
  lead  C4 [D#4 D4] G4 [C5 G4]
```

Una `x` es un golpe y un `.` es silencio. Con eso ya tienes un drop.

![CICADA Studio](docs/studio.png)

## Qué puedes hacer

- **Escribir y oír al instante.** Cada cambio suena en el momento, sin
  cortar la música ni volver al principio.
- **Ver lo que suena.** Los golpes se iluminan en el código mientras suenan.
- **Mezclar a mano.** Un fader y un medidor por pista, silenciar (M) y solo
  (S), y repetir una sección en bucle con `Ctrl+L`.
- **Sonido gordo de fábrica.** Kicks con distorsión, sintes, filtros,
  delay, reverb, y un limitador que deja la mezcla alta sin romperse.
- **Samplear.** Arrastra un audio a la ventana, elige el tramo y trocéalo.
  También desde un enlace de YouTube.
- **Visuales que se mueven con tu tema.** Fractales, túneles, cubos de neón,
  caleidoscopios y más. Cada tema tiene su paleta y sus escenas, y cambian
  con cada sección y cada frase.
- **Exportar en un clic** a WAV y a MP4, listo para subir.

## Visuales

Cada pista hace algo en pantalla sin que escribas nada: el kick lanza
ondas, el snare corta la imagen, el bajo la hace ondular y los sintes la
vuelven caleidoscopio, espiral o mandala. Si quieres decidirlo tú:

```text
ver kick texto "GABBER"
ver drop cubos rosa
```

| Drop | Break |
| --- | --- |
| ![Un drop](docs/drop.png) | ![Un break](docs/break.png) |

## Instalar

1. Descarga **`cicada-setup.exe`** desde
   [la última versión](https://github.com/miguelacaceresrios/cicada/releases/latest).
2. Ábrelo y pulsa **Instalar**. No pide permisos de administrador.
3. Abre **CICADA Studio** desde el menú Inicio y pulsa **F5**.

Trae ejemplos en `Documentos\CICADA\ejemplos` y se actualiza solo: cuando
haya una versión nueva, Studio te lo avisa.

> Windows puede avisar de que el instalador no está firmado. Pulsa «Más
> información» y luego «Ejecutar de todas formas».

Para exportar vídeo hace falta [FFmpeg](https://ffmpeg.org). Si no lo
tienes, Studio te ofrece instalarlo.

## Aprender

Studio trae guías paso a paso (tecla **F1**) con ejemplos que suenan con un
clic. También puedes leerlas aquí:

| Guía | |
| --- | --- |
| [Primeros pasos](docs/guias/01-primeros-pasos.md) | Golpes, silencios y tempo |
| [Notas y sonidos](docs/guias/02-notas-y-sonidos.md) | Sintes y melodías |
| [Secciones](docs/guias/03-secciones.md) | Intro, build, drop y break |
| [Efectos](docs/guias/04-efectos.md) | Filtros, delay, reverb y estéreo |
| [Azar](docs/guias/05-azar.md) | Patrones que varían |
| [Visuales](docs/guias/06-visuales.md) | Qué se ve y cómo cambiarlo |
| [Cadenas](docs/guias/07-cadenas.md) | Fondos propios, paso a paso |
| [Samples](docs/guias/08-samples.md) | Traer un audio y trocearlo |
| [Diseño de sonido](docs/guias/09-sonido.md) | Kicks, ondas y efectos a fondo |

## Licencia

CICADA es libre y gratuito, bajo licencia [MIT](LICENSE). Usa las fuentes
[JetBrains Mono](https://www.jetbrains.com/lp/mono/) e
[Inter](https://rsms.me/inter/), con licencia SIL Open Font License.
