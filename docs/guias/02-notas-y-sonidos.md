# Notas y sonidos

Darle un sonido a una pista y tocar notas con ella.

## Dale un sonido a una pista

`bajo = synth saw` crea una pista llamada `bajo` que suena con una onda de sierra. Hay tres ondas: `saw`, `square` y `sine`.

```cicada
bpm 180
length 4

bajo = synth saw gain 0.5

kick x...x...x...x...
bajo C1 C1 G0 C1
```

> Cambia `saw` por `square` o por `sine`: square muerde, sine es suave.

## Cómo se escriben las notas

La letra en mayúscula y la octava detrás: `C1` es un do grave y `C4` el do del centro del piano. El sostenido va en medio (`C#2`) y el bemol en minúscula (`Bb1`). `~` es un silencio.

Las notas se separan con espacios.

```cicada
bpm 180
length 4

lead = synth square gain 0.3

kick x...x...x...x...
lead C4 ~ G4 ~ D#4 ~ G4 C5
```

> Sube la melodía una octava: `C5` en vez de `C4`.

## Dos notas en un paso

`[ ]` mete varios pasos en el hueco de uno.

```cicada
bpm 180
length 4

bajo = synth saw gain 0.5

kick x...x...x...x...
bajo C1 C1 [G0 A#0] C1
hat  x x x [x x]
```

> Prueba `[C1 C2 C1]` en el último paso del bajo.

## Más fuerte o más suave

`gain` sube o baja una pista. 1 es lo normal; 0.5, la mitad.

```cicada
bpm 180
length 4

bajo = synth saw gain 0.5
lead = synth square gain 0.25

kick x...x...x...x...
bajo C1 C1 G0 C1
lead C4 ~ G4 ~
```

> Sube el `gain` del lead a 0.6 y verás que se come al bajo.

## Cada ciclo, otra cosa

Entre `<` y `>`, cada ciclo toca el siguiente elemento. Un bajo que cambia de compás en compás sin escribir una sección por compás.

```cicada
bpm 180
length 8

bass = synth saw gain 0.5 lpf 900

kick x...x...x...x...
bass <[C2 C2 G1 C2] [D#2 D#2 A#1 D#2]>
```

> Añade un tercer compás: `[G1 G1 D2 G1]` dentro de los `< >`.
