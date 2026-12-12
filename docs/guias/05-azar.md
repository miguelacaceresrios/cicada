# Azar

Que el patrón respire como si lo tocara alguien, pero que tu tema suene igual cada vez que lo pongas.

![Hats y ruidos que caen al azar sobre el kick](img/05.jpg)

## A veces sí, a veces no

`?` es un golpe que suena a veces. `prob` dice cuántas: 0.7 es casi siempre y 0.2 casi nunca.

```cicada
bpm 200
length 4

kick x...x...x...x...
hat  x?x?x?x?x?x?x?x? gain 0.55 prob 0.7
```

> Baja `prob` a 0.2 y el hat se vacía.

## Repite un paso

`a*n` repite un paso n veces dentro de su hueco: `?*16` son dieciséis golpes, cada uno a su suerte. Una lluvia de ticks sin escribirlos uno a uno.

```cicada
bpm 200
length 4

tick = hat gain 0.3 pan 0.5

kick x...x...x...x...
tick ?*16 prob 0.3
```

> Cambia `?*16` por `x*16`: suenan todos.

## El mismo azar siempre

`seed` es la semilla del azar. Con la misma, sale todo idéntico: exportas mil veces y es el mismo tema. Cambiarla es como volver a tirar los dados. También cambia los colores y los fondos de las visuales.

```cicada
bpm 200
seed 7
length 4

ruido = snare gain 0.35 hpf 2000 reverb 0.4

kick  x...x...x...x...
ruido ..?...?...?...?. prob 0.4
```

> Cambia a `seed 8`: otro patrón, igual de fijo.
