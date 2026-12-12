# Notas y sonidos

Un bajo que empuja y un lead que se queda en la cabeza. Aquí creas tus sintes y les pones notas.

![Un bajo de sierra y un lead tocando en CICADA](img/02.jpg)

## Crea un sinte

`bajo = synth saw` crea una pista llamada `bajo` con una onda de sierra. El nombre lo eliges tú. Hay tres ondas básicas: `saw` (sierra), `square` (cuadrada) y `sine` (senoidal).

```cicada
bpm 180
length 4

bajo = synth saw gain 0.5

kick x...x...x...x...
bajo C1 C1 G0 C1
```

> Cambia `saw` por `square` o `sine`: la cuadrada muerde y la senoidal es un sub redondo.

## Escribe notas

La letra va en mayúscula y la octava detrás: `C1` es un do grave, `C4` el do del medio del piano. El sostenido va en medio (`C#2`) y el bemol en minúscula (`Bb1`). `~` es silencio.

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

Lo que va entre `[ ]` cabe en el hueco de un solo paso. Así salen los redobles y los bajos que rebotan.

```cicada
bpm 180
length 4

bajo = synth saw gain 0.5

kick x...x...x...x...
bajo C1 C1 [G0 A#0] C1
hat  x x x [x x]
```

> Prueba `[C1 C2 C1]` en el último paso del bajo.

## El volumen de cada pista

`gain` es el fader de la pista: 1 es normal y 0.5, la mitad. En Studio también puedes arrastrar el fader de la pista y el número se escribe solo.

```cicada
bpm 180
length 4

bajo = synth saw gain 0.5
lead = synth square gain 0.25

kick x...x...x...x...
bajo C1 C1 G0 C1
lead C4 ~ G4 ~
```

> Sube el lead a `gain 0.6` y oye cómo se come al bajo.

## Un compás distinto cada vez

Entre `<` y `>`, cada compás toca el siguiente elemento. Un bajo que cambia de acorde sin escribir el tema entero.

```cicada
bpm 180
length 8

bass = synth saw gain 0.5 lpf 900

kick x...x...x...x...
bass <[C2 C2 G1 C2] [D#2 D#2 A#1 D#2]>
```

> Añade un tercer compás: `[G1 G1 D2 G1]` dentro de los `< >`.
