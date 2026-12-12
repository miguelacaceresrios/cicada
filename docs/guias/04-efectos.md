# Efectos

De un bombo limpio a un kick que rompe los altavoces. Filtros, distorsión, eco, sala y estéreo.

![Un kick distorsionado y un lead con eco](img/04.jpg)

## Filtros

`lpf` quita agudos y `hpf` quita graves. Van donde creas el sonido porque afectan a toda la pista.

```cicada
bpm 195
length 4

bajo = synth saw lpf 250 gain 0.55

kick x...x...x...x...
bajo C1 C1 G0 C1
```

> Baja el `lpf` a 120 y te queda un sub puro. Súbelo a 3000 y el bajo grita.

## Distorsión

`dist` va de 0 a 1. Ese es el sonido gabber: un bombo saturado hasta que casi es un tono.

```cicada
bpm 195
length 4

kick X...x...X...x... dist 0.9
```

> Compara `dist 0`, `dist 0.5` y `dist 1`.

## Eco y sala

`delay` y `reverb` dicen cuánto de la pista manda al eco y a la sala, de 0 a 1. Un lead seco suena de garaje; con sala, de rave.

```cicada
bpm 195
length 4

plomo = synth square hpf 500 delay 0.35 reverb 0.3 gain 0.28

kick  X...x...X...x... dist 0.9
plomo C4 [D#4 D4] G4 [C5 G4]
```

> Pon `reverb 1` y escucha la cola alargarse.

## Izquierda y derecha

`pan` coloca la pista en el estéreo: -1 a la izquierda, 0 en el centro y 1 a la derecha. El kick y el bajo, siempre al centro.

```cicada
bpm 195
length 4

kick   X...x...X...x... dist 0.9
snare  ....x.......x... pan -0.6
hat    x?x?x?x?x?x?x?x? gain 0.5 pan 0.6
```

> Con auriculares se nota mejor. Cambia los dos `pan` de lado.
