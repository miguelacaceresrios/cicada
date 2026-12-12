# Visuales

Tu tema también se ve. Cada pista mueve algo en pantalla y cada sección tiene su mundo, sin que escribas nada. Aquí aprendes a decidirlo tú.

![Visuales de CICADA: un fractal de colores en pleno drop](img/06.jpg)

## Cada pista se ve

Sin escribir nada, el kick lanza ondas, el snare corta la imagen, el hat echa chispas, el bajo la hace ondular y los sintes agudos la vuelven caleidoscopio, espiral o mandala. Cada tema saca su propia paleta, y cada pocos compases la cámara gira, se acerca o se pliega en espejo.

```cicada
bpm 195
length 8

plomo = synth square gain 0.28 hpf 450

kick  X...x...X...x... dist 0.85
snare ....x.......x...
hat   x?x?x?x?x?x?x?x? gain 0.5
plomo C4 [D#4 D4] G4 [C5 G4]
```

> Quita una pista y mira qué desaparece.

## Elige la forma

`ver pista forma` decide qué dibuja una pista, y puedes añadirle un color.

- formas: `onda`, `zoom`, `corte`, `chispas`, `anillo`, `caleidoscopio`, `liquido`, `espiral`, `plasma`, `mandala`, `nada`
- colores: `rojo`, `naranja`, `amarillo`, `verde`, `cian`, `azul`, `violeta`, `rosa`, `blanco`

```cicada
bpm 195
length 8

plomo = synth square gain 0.28 hpf 450

ver plomo mandala violeta

kick  X...x...X...x... dist 0.85
plomo C4 [D#4 D4] G4 [C5 G4]
```

> Cambia `mandala` por `espiral` o por `plasma`.

## Un fondo para cada parte

Dentro de una sección, `ver` y un fondo cambian solo esa parte. Hay once: `tunel`, `rejilla`, `rayos`, `niebla`, `fractal`, `hiperespacio`, `flor`, `portal`, `aceite`, `cubos` e `hipnosis`. Si no pones ninguno, cada sección elige el suyo.

```cicada
bpm 195

intro 4:
  energy 0.3
  ver niebla
  kick x...x...x...x...

drop 8:
  energy 1
  ver portal
  kick  X...x...X...x... dist 0.85
  snare ....x.......x...
```

> Cambia `portal` por `cubos`, `aceite` o `hiperespacio`.

## Tu nombre en pantalla

`texto "…"` hace que una palabra entre de golpe con cada golpe de la pista.

```cicada
bpm 195
length 8

ver kick texto "GABBER" blanco

kick  X.x.X.x.X.x.X.[xx] dist 1
snare ....x.......x...
```

> Escribe tu nombre de artista en vez de GABBER.
