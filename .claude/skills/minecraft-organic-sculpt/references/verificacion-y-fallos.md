# Verificación, coste en survival y fallos vistos

Contenido: 1. Bucle de verificación · 2. Coste y entrega por piezas · 3. Fallos y arreglos · 4. Qué decir en el informe.

## 1. Bucle de verificación

Comprobar los archivos ya escritos, no lo que el generador cree haber escrito.

1. **Reabrir**: `verify_litematic.py *.litematic --manifest manifest.json --spawn`. Lee con `litemapy` si está (lector independiente del escritor; en el ejemplo se leyó así) y comprueba: tamaño y bbox real, bloques no-aire = manifest, ids/propiedades válidos en 1.20.1, sin gravedad ni inflamables ni lava, linternas/botones apoyados, y suelos spawneables = 0 con las piezas juntas.
2. **Importar** en Ouranix a 1.20.1 y comparar `blocks_placed` = bloques por pieza ; `inspect_region(mode="material_list")` = `materiales.md`.
3. **Renderizar varios ángulos** (`scripts/ouranix_view.py ... --views front,back,left,right,q34,top`) y **mirar cada imagen** con atención. En el ejemplo, el primer render mostró manchas grises que el log no enseñaba.
4. **Comparar con la referencia** (si la hay): `ref_compare` con `landmarks` o `multiview_diff`; revisa `mirror_detected`.
5. **Iterar al menos dos veces**: cada vuelta = cambiar el script, regenerar (segundos), reimportar y volver a mirar. Anota qué cambió.
6. **Silueta a distancia**: reduce la imagen o aléjate; si lo importante (cuernos, alas, cola) no se reconoce, cambia volúmenes.
7. **Planta y contacto con el suelo**: una vista superior (`top`) y que los pies toquen y=0.
8. Sin pruebas en el juego, dilo ("no probado en el juego").

## 2. Coste y entrega por piezas

- Contar bloques por pieza y por material (`materiales.md`: total + shulkers de 1.728 + stacks de 64 + sueltos). Los bloques de lava en cubos no apilan.
- Hueco de grosor 2 = lo que lo hace construible. Ejemplo medido: wyvern de 177x118x113 con 3 piezas = 71.149 bloques (~88 k con anti-spawn); totem de 60 de alto: 12.829 macizo vs 7.482 hueco.
- Una `.litematic` por pieza con **origen explícito** (esquina mínima) en `manifest.json` y en el README: en Litematica pon el origen del placement en (esquina base + origen). Orden de colocación: suelo/soportes, cuerpo, alas/colgantes, detalles.
- Las piezas no deben solaparse; verifica con el manifest (`origin`, `size`).
- Formas colgantes: avisa de andamios.
- Si el usuario quiere sin anti-spawn en el Overworld, es opcional; en el Nether no lo es.

## 3. Fallos y arreglos (vistos en este proyecto)

| Fallo | Qué pasó | Arreglo |
|---|---|---|
| Colores de rampa que no se parecen a la referencia | murallas y titán verde olivo frente a referencias rojo/naranja  | comparar paleta con `palette_sheet` y la referencia antes de gastar 2 M de bloques; corregir la rampa, no el modelo |
| Titán muy oscuro en `titan.png` | cuerpo olivo oscuro sobre lava y sombra | ya lleva rampa de calor desde abajo; falta más borde claro en cuernos y dientes |
| Manchas grises/negras en el cuerpo | `light=0.5+...` hace que la oclusión caiga en el primer paso | sesgo `0.62` y rampa con menos negro |
| Patas como columnas | capsulas rectas | codo/rodilla desplazados y pie ancho (pendiente de mejorar en el ejemplo) |
| Alas como lámina plana | membrana sin curva | `sag` > 0, dedos macizos, borde oscuro; considerar dos capas |
| Tentáculos "como carne colgando" | barbas pequeñas con ventosas apenas visibles | solo ventosas con r >= 1.8, o quitarlas |
| Anti-spawn que cambia el aspecto | una losa inferior baja medio bloque cada suelo; un botón casi no se ve | botón donde importe la silueta (tonos claros/oscuros), losa del tono del bloque en el resto; revisar en render |
| Id de otra versión | `iron_chain`, `pale_oak_*` | `B()` falla; usa `chain`, no copies ids de skills 1.21.11 |
| Lava en el schematic | la fuente no fue fiable | cubetas cerradas y colocar a mano |
| Mesh con agujero | el relleno se escapa y sale solo superficie | cerrar el mesh o aceptar `surface` |
| Importa y se ve vacío o cortado | origen mal sumado | `offset = origin + (esquina base)`; ver `ouranix_view.py` |
| Cámara de render dentro del modelo | `max_dist` bajo o cámara muy cerca | `R = 1.25 x tamaño máximo`, `max_dist >= 800` |
| Mundo temporal que se acumula en Ouranix | olvidar borrar | `ouranix_delete_world` (el script lo hace salvo `--keep`) |

## 4. Qué decir en el informe

Ficheros creados con rutas absolutas, comandos ejecutados y resultado (bloques, bbox, comprobaciones OK/FALLO), imágenes revisadas y qué se corrigió entre iteraciones, lo no probado (juego, Litematica real, GLB/PLY), y las debilidades visibles que quedan.
