# Anatomía, alas, pintado y base: cifras que funcionaron

Unidades en bloques; y arriba; la criatura mira a +z. Por debajo de estas escalas el detalle se pierde.

## Proporciones
- Wyvern/dragón: cabeza 40-42 de largo (`L`; por debajo de 36 ojos y dientes no se leen), cuello 35-45 en S, torso 35-45, cola 90-120. Envergadura 150-180.
- Figura humana alada: 70-80 de alto; cabeza de radio 4-5 (algo grande: a 3 no hay cara); alas 40-50 cada una.
- Radios de torso no constantes: cadera 10, cintura 8.5, pecho 12.

## Gesto
- Una sola curva de cola a nuca. Si el torso y el cuello forman un tubo recto, falta gesto.
- Contrapposto en figuras: cadera a un lado, pecho y cabeza al contrario; falda en S con cola hacia atrás.
- Asimetría: un ala alzada y otra abierta; un brazo arriba y otro ofreciendo.

## Pata digitígrada (`leg`)
muslo 17, tibia 16, metatarso 11, `r` 8.4, `toe` 9.5. La rodilla apunta adelante y el corvejón atrás y alto. Coloca las almohadillas sobre roca puesta a su medida (elipsoide `ROCK` bajo cada pie).

## Cabeza (`head`)
`L` = largo cráneo-hocico, `gape` 25-35 grados. Gírala respecto al cuerpo para verla en tres cuartos. El ojo es una bola clara con pupila en rendija bajo la ceja oscura (`BROW`). No le pases `displace`. Cara humana: `face(f, centro, fondo)` pinta una matriz de 9x12 sobre un plano; no la modeles con huecos.

## Ala de membrana (`bat_wing`)
`r` 4.6. Húmero ~30, antebrazo ~20, 4 dedos de 30-45, `billow` 8.5, `scallop` 0.3. La z de las puntas debe variar 20-50 bloques entre dedos. Membrana de radio 0.9 (con menos quedan agujeros). Triángulos degenerados (muñeca) no rellenan: `sdf` lo trata por aristas.

## Ala de plumas (`feather_wing`)
Cada pluma se curva y varía de largo (mechones de tres). `length` 17-23, 8-10 primarias, 7-9 secundarias, 3 capas separadas a lo largo de la normal. Normal ligeramente hacia dentro y puntos con z distinta (hombro -4, muñeca -10, punta 0). Gradiente: coberteras claras, primarias oscuras, puntas de acento.

## Tela
`spine(..., fold=(0.3, 9, 0.12))` en faldas; radio 4 en cintura a 11 en el bajo. Las mangas son un `spine` corto más dos triángulos colgantes cortos. Las fajas, `spine` con `squash=(1, 0.4)`.

## Pintado
- Rampas monótonas en tono y valor. Mezclar beige con lila o terracota roja con rojo puro da moteado.
- Cuidado con lo que parece neutro: `white_terracotta` es beige, `light_gray_terracotta` marrón.
- Sin `black_concrete` en ropa o zonas grandes: los pliegues parecen agujeros.
- Escamas: `period` 5.5-7, `scale` 0.35-0.4, `cols` (escamas alrededor) 6-10, `dither` 0. Membrana: `dither` 0.6, poca luz por normal.
- Figura sobre alas claras: ropa oscura, ribete de oro.

## Base
Peana escalonada radio 24-41, peña con 45-70 bultos, 3-6 agujas o columnas, arbustos de hojas `persistent`, matas de bloques de color y cristales que repitan el acento de la criatura. Las plantas pequeñas (hierba, flores) se sueltan si se actualizan sobre algo que no sea tierra: en el juego, pégalas sin actualizaciones o bórralas.

## Límites conocidos de `smooth.py`
Solo materiales con losa/escalera (prismarina, piedra, ladrillos, madera del Nether...); terracota y concreto quedan cúbicos. Escaleras siempre `shape=straight`. Se verificó que Ouranix las renderiza; no se probó en el juego.
