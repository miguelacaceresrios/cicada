# Secciones

Un tema no es un loop: sube, revienta y respira. Aquí lo partes en intro, build, drop y break.

![Un drop con su fondo y la línea de tiempo de secciones](img/03.jpg)

## Las partes del tema

Una sección es un nombre, cuántos compases dura y dos puntos. Lo que suena en ella va debajo, con dos espacios delante.

```cicada
bpm 190

intro 2:
  kick x...x...x...x...

drop 4:
  kick  X...x...X...x...
  snare ....x.......x...
```

> Mira la línea de tiempo abajo: cada parte tiene su color y un clic te lleva a ella.

## Energía

`energy` va de 0 a 1 y dice cuánto empuja esa parte: lo calmado que está el break o lo que revienta el drop. Las visuales se aceleran y se encienden con ella.

```cicada
bpm 190

intro 2:
  energy 0.2
  kick x...x...x...x...

drop 4:
  energy 1
  kick  X...x...X...x... dist 0.85
  snare ....x.......x...
```

> Baja la energía del drop a 0.3 y mira cómo se apaga la imagen.

## Lo que suena siempre

Una línea fuera de las secciones suena en todas. Perfecto para el hat que no para nunca.

```cicada
bpm 190

hat x?x?x?x?x?x?x?x? gain 0.5

intro 2:
  kick x...x...x...x...

drop 4:
  kick  X...x...X...x...
  snare ....x.......x...
```

> Mete el hat dentro del drop: la intro se queda desnuda.

## Un tema entero

`intro`, `build`, `drop`, `break` y `outro` le dicen a CICADA qué es cada parte, y cada una se ve distinta. `drop2` también cuenta como drop.

```cicada
bpm 190

bajo = synth saw gain 0.5 lpf 900

hat x?x?x?x?x?x?x?x? gain 0.5

intro 4:
  energy 0.3
  kick x...x...x...x...

build 4:
  energy 0.6
  kick  x...x...x...x...
  snare ....x.......[xx]x
  bajo  C1 ~ C1 ~

drop 8:
  energy 1
  kick  X...x...X...x... dist 0.85
  snare ....x.......x...
  bajo  C1 C1 G0 C1

break 4:
  energy 0.2
  bajo C2 ~ G1 ~
```

> Con `Ctrl+L` repites en bucle la parte que suena, para pulirla sin volver al principio.
