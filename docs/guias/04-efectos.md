# Efectos

Filtros, distorsión, eco, reverb y estéreo.

## Filtros

`lpf` quita agudos y `hpf` quita graves. Van donde declaras el sonido, porque cambian toda la pista.

```cicada
bpm 195
length 4

bajo = synth saw lpf 250 gain 0.55

kick x...x...x...x...
bajo C1 C1 G0 C1
```

> Baja el `lpf` a 120: el bajo se vuelve un sub puro. Súbelo a 3000.

## Distorsión

`dist` va de 0 a 1: de un bombo limpio a un kick gabber.

```cicada
bpm 195
length 4

kick X...x...X...x... dist 0.9
```

> Prueba `dist 0`, `dist 0.5` y `dist 1`.

## Eco y sala

`delay` y `reverb` dicen cuánto de la pista va al eco y a la sala, de 0 a 1.

```cicada
bpm 195
length 4

plomo = synth square hpf 500 delay 0.35 reverb 0.3 gain 0.28

kick  X...x...X...x... dist 0.9
plomo C4 [D#4 D4] G4 [C5 G4]
```

> Pon `reverb 1` y escucha la cola alargarse.

## Izquierda y derecha

`pan` coloca una pista: -1 a la izquierda, 0 en el centro y 1 a la derecha.

```cicada
bpm 195
length 4

kick   X...x...X...x... dist 0.9
snare  ....x.......x... pan -0.6
hat    x?x?x?x?x?x?x?x? gain 0.5 pan 0.6
```

> Con auriculares se nota mejor. Cambia los dos `pan` de lado.
