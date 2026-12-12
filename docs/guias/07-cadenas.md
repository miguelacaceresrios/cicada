# Cadenas

Para cuando los fondos de serie se te quedan cortos: arma el tuyo pieza a pieza, como en un live de visuales.

![Un fondo hecho con una cadena: rayas plegadas en caleidoscopio](img/07.jpg)

## Una fuente

`visual drop:` arma el fondo del drop. La primera línea de debajo es la fuente, de donde sale la imagen: `rayas`, `ruido`, `celdas`, `forma`, `degradado` o un fondo de los de siempre, como `portal`.

```cicada
bpm 190

visual drop:
  rayas 20

drop 8:
  kick X...x...X...x... dist 0.9
```

> Cambia `rayas 20` por `celdas 6` o por `portal`.

## Paso a paso

Debajo de la fuente, un efecto por línea, en orden, como una cadena de pedales: `caleido` lo pliega en espejos, `gira` lo hace girar y `color` lo tiñe.

```cicada
bpm 190

visual drop:
  rayas 20
  caleido 6
  gira 0 0.05
  color violeta

drop 8:
  kick X...x...X...x... dist 0.9
```

> Cambia `caleido 6` por `caleido 12`.

## Que baile con la música

Un número puede ser un patrón, `[4 6 8 12]`, que cambia en cada paso del compás, o una pista: `kick*0.1` salta con cada kick.

```cicada
bpm 190

visual drop:
  rayas 20
  caleido [4 6 8 12]
  gira kick*0.1 0.05
  ondula ruido 0.2

drop 8:
  kick  X...x...X...x... dist 0.9
  snare ....x.......x...
```

> Prueba `zoom kick*0.5` debajo de `rayas`.

## Estelas

`eco` deja debajo el rastro de lo que acaba de pasar, un poco acercado. Es el efecto de túnel que se traga la imagen.

```cicada
bpm 190

bajo = synth saw gain 0.5 lpf 900

visual break:
  flor
  caleido 8
  zoom bajo*0.5
  eco 0.92 0.015

break 8:
  bajo C2 ~ G1 ~
```

> Quita la línea del eco y mira la diferencia.
