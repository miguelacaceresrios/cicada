# Samples

La vieja escuela del gabber: coges un tema que todos conocen, lo aceleras a 190 y lo destrozas. Aquí se hace en cuatro líneas.

![Una melodía troceada sonando sobre el kick](img/08.jpg)

## Un audio

`sample` toca un archivo de audio. Para traer el tuyo, pulsa **importar** arriba o arrastra el archivo a la ventana; también vale un enlace de YouTube. Aquí usamos una melodía de ejemplo de ocho notas.

```cicada
bpm 128
length 4

melodia = sample "sonidos/melodia.wav"

melodia x
```

> Pon `melodia x x` para oírla dos veces por ciclo: cada golpe corta al anterior.

## A tempo de hardcore

`bpm 128` dice a qué tempo está el audio original, y CICADA lo lleva al tempo de tu tema. Ese salto de 128 a 190 es todo el truco.

```cicada
bpm 190
length 4

melodia = sample "sonidos/melodia.wav" bpm 128

kick    X...x...X...x... dist 0.9
melodia x
```

> Quita `bpm 128` y escucha cómo se descuadra.

## En trozos

`trozos 8` la parte en ocho trozos iguales, y cada número toca uno. En orden suena igual que entera; desordenada, ya es tuya.

```cicada
bpm 190
length 4

melodia = sample "sonidos/melodia.wav" bpm 128 trozos 8

kick    X...x...X...x... dist 0.9
melodia 0 1 2 3 4 5 6 7
```

> Prueba `7 6 5 4 3 2 1 0`.

## Tu versión

Repite, salta y deja huecos: así se hace un bootleg.

```cicada
bpm 190
length 8

melodia = sample "sonidos/melodia.wav" bpm 128 trozos 8

kick    X...x...X...x... dist 0.9
snare   ....x.......x...
melodia 0 0 2 ~ 4 4 [6 7] ~
```

> Añade otra línea con notas: `melodia C5 ~ G4 ~`. Una línea toca trozos o notas, no las dos cosas.

## Que se derrita

Para que el sample se funda con el gabber en vez de ir pegado encima: `dist` lo satura, `crush` lo rompe y `pump` lo hace agacharse con cada kick.

```cicada
bpm 200
length 8

melodia = sample "sonidos/melodia.wav" bpm 128 trozos 8 dist 0.6 crush 0.5 pump 0.8 hpf 300

kick    X...x...X...x... dist 0.95
melodia 0 0 2 ~ 4 4 [6 7] ~
```

> Sube `crush` a 1 y `pump` a 1: queda destrozado y bombeando.

## De corrido

Un patrón dura un ciclo: `tema x` vuelve a empezar el tramo en cada compás. Para que un tema largo suene seguido, al importarlo elige **por compás**: lo trocea en un trozo por compás y escribe `tema <0 1 2 …>` con `ciclos`, que recorre un trozo en cada ciclo.

```cicada
bpm 128
length 4

melodia = sample "sonidos/melodia.wav" ciclos 1 trozos 2

kick    x...x...x...x...
melodia <0 1>
```

> Aquí la melodía cabe en un ciclo y se parte en dos: `<0 1>` toca la primera mitad en un ciclo y la segunda en el siguiente. Con un tema de 16 compases, `ciclos 16 trozos 16` y del 0 al 15.

## Un tramo

Con un tema largo, `desde` y `hasta` eligen la parte, en segundos. Al importar puedes elegirla escuchándola.

```cicada
bpm 190
length 4

melodia = sample "sonidos/melodia.wav" desde 0.94 bpm 128 trozos 4

kick    X...x...X...x... dist 0.9
melodia 0 1 [2 2] 3
```

> Cambia `desde 0.94` por `desde 0` y `trozos 4` por `trozos 8`.
