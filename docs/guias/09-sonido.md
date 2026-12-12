# Diseño de sonido

El kick de tu género, el supersaw de hardstyle, la 303 que chilla. Aquí afinas cada sonido hasta que sea el tuyo.

![Un supersaw y un kick hardstyle sonando en CICADA](img/09.jpg)

## Un kick para cada género

Detrás de `kick` va su estilo: `gabber`, `hardstyle`, `frenchcore`, `donk` o `techno`. Cada uno es una receta distinta, lista para sonar.

```cicada
bpm 150
length 4

kick = kick hardstyle

kick x...x...x...x...
```

> Cambia `hardstyle` por `frenchcore`, luego por `donk`.

## Afinar y alargar

`tune` dice a qué nota cae el kick, en hercios, y `decay` cuánto dura su cola, en segundos.

```cicada
bpm 150
length 4

kick = kick hardstyle tune 45 decay 0.6

kick x...x...x...x...
```

> Prueba `tune 60 decay 0.2`: más agudo y más corto.

## Notas con forma

`attack`, `decay`, `sustain` y `release` dan forma a cada nota. Con `decay` y sin `sustain`, la nota cae sola: un pluck.

```cicada
bpm 150
length 4

pluck = synth saw decay 0.25 gain 0.4

pluck C4 D#4 G4 D#4 C5 G4 D#4 C4
```

> Pon `attack 0.3 release 0.8` y quita `decay`: ahora es un pad.

## Supersaw

`voices` pone varias sierras por nota y `detune` las desafina entre sí. Es el lead gordo del hardstyle y del hard bass, el que llena el festival.

```cicada
bpm 150
length 4

lead = synth saw voices 7 detune 0.4 gain 0.25 reverb 0.4 sala 0.9

lead C5 ~ D#5 ~ G5 ~ D#5 ~
```

> Prueba `voices 1`: el mismo lead, delgado.

## Ondas con nombre

`hoover` es el clásico de rave, `reese` un bajo que se mueve y `acid` una 303 que chilla. `glide` arrastra de una nota a la siguiente.

```cicada
bpm 140
length 4

acid = synth acid lpf 300 res 0.85 glide 0.06 gain 0.5

acid C2 C3 C2 D#2 C2 G2 C3 A#2
```

> Sube `res` a 1 y baja `lpf` a 200.

## El orden de los efectos

Los efectos suenan en el orden en que los escribes, como pedales en fila. Romper y luego filtrar queda oscuro; filtrar y luego romper, áspero.

```cicada
bpm 150
length 4

bajo = synth saw fold 0.7 lpf 500 gain 0.4

bajo C2 ~ C2 ~ D#2 ~ G1 ~
```

> Escribe `lpf 500 fold 0.7` en vez de `fold 0.7 lpf 500` y escucha la diferencia.

## Un eco y una sala para cada pista

`tiempo` es la separación del eco, en tiempos, y `feedback` cuántas veces se repite. `sala` va de un cuarto (0) a una nave (1).

```cicada
bpm 150
length 4

lead = synth square decay 0.15 gain 0.3 delay 0.5 tiempo 0.75 feedback 0.6 reverb 0.3 sala 0.2

lead C5 ~ ~ ~ G4 ~ ~ ~
```

> Cambia a `tiempo 0.25` y `sala 1`.
