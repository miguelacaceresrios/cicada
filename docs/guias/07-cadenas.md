# Cadenas

Armar un fondo paso a paso, a la manera de Hydra y Strudel.

## Una fuente

`visual drop:` arma el fondo del drop. Debajo, la primera línea es una fuente: `rayas`, `ruido`, `celdas`, `forma`, `degradado` o un fondo como `portal`.

```cicada
bpm 190

visual drop:
  rayas 20

drop 8:
  kick X...x...X...x... dist 0.9
```

> Cambia `rayas 20` por `celdas 6` o por `portal`.

## Paso a paso

Debajo de la fuente, una cosa por línea: `caleido` hace espejos, `gira` la hace girar y `color` la tiñe.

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

## Que se mueva con la música

Un número puede ser un patrón `[4 6 8 12]`, que cambia en cada paso del ciclo, o una pista: `kick*0.1` salta con el kick.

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

`eco` deja debajo el rastro del frame anterior, acercado un poco.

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
