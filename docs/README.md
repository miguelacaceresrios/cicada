# Documentación de CICADA

| Documento | Para qué |
| --- | --- |
| [Guías](guias/) | Nueve guías paso a paso: lo primero para aprender. En Studio, **guías** o `F1`. |
| [LANGUAGE.md](LANGUAGE.md) | Referencia del lenguaje: todo lo que el parser acepta, con sus rangos y sus errores. |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Cómo está hecho por dentro: IR, audio, visuales, Studio y tests. |
| [CHANGELOG.md](../CHANGELOG.md) | Qué cambia en cada versión. |

## Guías

| | |
| --- | --- |
| [01 · Primeros pasos](guias/01-primeros-pasos.md) | Golpes, silencios y tempo |
| [02 · Notas y sonidos](guias/02-notas-y-sonidos.md) | Declarar un synth y tocar notas |
| [03 · Secciones](guias/03-secciones.md) | Intro, build, drop y break |
| [04 · Efectos](guias/04-efectos.md) | Filtros, delay, reverb y estéreo |
| [05 · Azar](guias/05-azar.md) | `?`, `seed` y por qué siempre suena igual |
| [06 · Visuales](guias/06-visuales.md) | Qué dibuja cada pista y cada sección, con `ver` |
| [07 · Cadenas](guias/07-cadenas.md) | Armar un fondo paso a paso, a la manera de Hydra/Strudel |
| [08 · Samples](guias/08-samples.md) | Traer un audio, acelerarlo y trocearlo |
| [09 · Diseño de sonido](guias/09-sonido.md) | Estilos de kick, ondas, la forma de cada nota y efectos en orden |

## Dónde va cada cosa

- **`examples/`** solo tiene música para escuchar y destripar.
- **`docs/guias/`** tiene las guías, en un Markdown mínimo que Studio enseña
  paso a paso: `# título`, un resumen, y por cada `## paso` un texto, un
  bloque ```` ```cicada ```` con una pieza entera y un `> reto`. Un test
  comprueba que cada ejemplo compila y tiene sus samples.
- **`docs/LANGUAGE.md`** se actualiza en el mismo cambio que toca el parser:
  si el parser acepta algo que no está aquí, es un fallo de la documentación.
- **`CHANGELOG.md`** recoge cada cambio visible para quien usa CICADA en la
  sección *Sin publicar*, y pasa a su versión al publicarla.
- Las capturas (`studio.png`, `drop.png`, `break.png`) se regeneran con
  `CICADA_STUDIO_SCREENSHOT` y `cicada frame`; ver
  [ARCHITECTURE.md](ARCHITECTURE.md#cicada-studio).
