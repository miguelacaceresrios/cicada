# Secciones

Partir la pieza en intro, build, drop y break.

## Partes de un tema

Una sección es un nombre, cuántos ciclos dura y dos puntos. Lo que suena en ella va debajo, con dos espacios delante.

```cicada
bpm 190

intro 2:
  kick x...x...x...x...

drop 4:
  kick  X...x...X...x...
  snare ....x.......x...
```

> Mira la ventana **secciones**: cada parte tiene su color.

## Energía

`energy` va de 0 a 1 y le dice a las visuales cuánto empujar en esa parte.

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

> Baja la energía del drop a 0.3 y mira las visuales.

## Lo que suena siempre

Una línea que no está dentro de ninguna sección suena en todas.

```cicada
bpm 190

hat x?x?x?x?x?x?x?x? gain 0.5

intro 2:
  kick x...x...x...x...

drop 4:
  kick  X...x...X...x...
  snare ....x.......x...
```

> Mueve el hat dentro del drop: ahora la intro queda más vacía.

## Un tema entero

`intro`, `build`, `drop`, `break` y `outro` cambian la escena de las visuales. `drop2` también es un drop.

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

> Renombra `break` a `outro` y cambia la escena.
