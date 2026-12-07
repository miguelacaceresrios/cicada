# Primeros pasos

Golpes, silencios y velocidad: lo mínimo para que suene algo.

## Tu primer kick

Cada `x` es un golpe y cada `.` un silencio. Todos los pasos de una línea reparten un ciclo: aquí hay dieciséis pasos y cuatro golpes.

```cicada
bpm 175
length 4

kick x...x...x...x...
```

> Cambia la primera `x` por `X`: ese golpe suena más fuerte. Lo que escribes se oye al momento.

## Más instrumentos

`kick`, `snare` y `hat` existen sin declarar nada. Cada línea es una pista, y todas suenan a la vez.

```cicada
bpm 175
length 4

kick   x...x...x...x...
snare  ....x.......x...
hat    ..x...x...x...x.
```

> Cambia el kick a `x.x.x.x.x.x.x.x.` y el pulso se dobla.

## Fuerte, flojo y a veces

`X` es un golpe fuerte y `?` suena solo algunas veces.

```cicada
bpm 175
length 4

kick   X...x...X...x...
snare  ....x.......x...
hat    x?x?x?x?x?x?x?x?
```

> Pon `?` en vez de `x` en el kick y escucha cómo tropieza.

## Más rápido

`bpm` es la velocidad, en golpes por minuto. El gabber vive entre 170 y 220.

```cicada
bpm 210
length 4

kick   X...x...X...x...
snare  ....x.......x...
hat    x?x?x?x?x?x?x?x?
```

> Prueba con 150 y con 230: todo se acelera a la vez.
