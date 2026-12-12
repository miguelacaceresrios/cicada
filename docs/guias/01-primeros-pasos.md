# Primeros pasos

En cinco minutos tienes un kick sonando a 175, y al final lo subes por encima de 200. Sin teclados ni piano roll: solo `x` y puntos.

![Un patrón de kick, snare y hat sonando en CICADA](img/01.jpg)

## Tu primer kick

Una `x` es un golpe y un `.` es silencio. Toda la línea dura un compás: aquí hay dieciséis pasos y cuatro golpes, el bombo de siempre.

```cicada
bpm 175
length 4

kick x...x...x...x...
```

> Cambia la primera `x` por `X` (mayúscula): ese golpe pega más fuerte. Lo que escribes se oye al momento, sin parar la música.

## Monta la batería

`kick`, `snare` y `hat` ya vienen listos, no hay que crearlos. Cada línea es una pista y todas suenan a la vez, como los canales de una caja de ritmos.

```cicada
bpm 175
length 4

kick   x...x...x...x...
snare  ....x.......x...
hat    ..x...x...x...x.
```

> Pon el kick en `x.x.x.x.x.x.x.x.`: el doble de golpes y la pista entera se acelera.

## Fuerte, flojo y a veces

`X` es un acento y `?` es un golpe que a veces suena y a veces no. Con eso el hat deja de sonar a metrónomo.

```cicada
bpm 175
length 4

kick   X...x...X...x...
snare  ....x.......x...
hat    x?x?x?x?x?x?x?x?
```

> Pon `?` en el kick y escucha cómo tropieza.

## Súbele

`bpm` es la velocidad. El hardcore va de 160 a 180, el gabber de 180 a 200 y el hakken pasa de 200 sin pedir permiso.

```cicada
bpm 210
length 4

kick   X...x...X...x...
snare  ....x.......x...
hat    x?x?x?x?x?x?x?x?
```

> Prueba 150 y luego 230: todo se mueve junto.
