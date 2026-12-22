# Recetas SDF y patrones

Contenido: 1. Primitivas y parámetros · 2. Patrones por motivo · 3. Lo que se vio bien y lo flojo · 4. Orden de escritura.

Primitivas base y patrones vistos en un proyecto anterior (decoración de Nether; sus generadores no están en este repo). Para criaturas completas usa `anatomy.py` y [anatomia.md](anatomia.md).

## 1. Primitivas y parámetros (scripts/sdf.py)

| Función | Uso | Parámetros que funcionaron |
|---|---|---|
| `ellipsoid(c, r, k)` | tronco, pecho, cráneo, hombros, pies | `k` 4-8 en masas grandes; `k=0` si no debe fundirse |
| `capsule(a, b, ra, rb, k)` | cuello, miembros, dedos, colas cortas | radios ahusados (muslo 6 a rodilla 4 a tobillo 3); `k` 3-4 |
| `tube(pts, radii, k)` | tentáculos, cola, cuernos, serpientes | `k` 0.8 por defecto; `k=0` en cuernos para aristas limpias |
| `carve(c, r)` | boca, cuencas, narinas, hueco | resta un elipsoide; las cuencas mayores que el ojo dejan marco |
| `displace(amp, scale, seed)` | rompe la elipse | amp 1.0-1.6, escala 6-7 (músculo/hide); escala 5 y amp 1.5 en rocas |
| `skin(thick)` | capa hueca | 2.0 para cuerpos; 1.5-1.8 para piezas pequeñas (cuernos, demonios a escala 1) |
| `bezier` + `tentacle` | curvas | `amp` 3-4 de ondulación helicoidal, radios r0 5.5-8 a r1 1.0 |
| `fan_cells(hub, p, q)` | membrana de ala | densidad 1.8, `sag` 1.2-1.5, `scallop` 0.2 en el borde libre, 0 en el último panel |

Convenciones: ejes x,y,z de Minecraft, y arriba; la criatura del ejemplo mira a +z (sur). Mide en bloques, no en fracciones. Construye en una rejilla local (`Field(lo, hi)` ya recorta cada primitiva a su caja) y escribe al mundo con `Grid.put`.

Truco de eficiencia: cada primitiva solo evalúa su caja envolvente, así que cientos de primitivas son baratas (el wyvern de ejemplo se genera en 3 s).

## 2. Patrones por motivo

**Tentáculos** (`sdf.tentacle` + `paint_tentacle`, usados en murallas este/oeste ): bezier de 4 puntos, tubo ahusado con ondulación en x/z que se anula en los extremos (`sin(pi t)**0.5`); lomo oscuro (rampa `flesh`), vientre pálido (rampa `belly`) hacia donde cae la gravedad, ventosas como anillos de `bone_block` con centro negro cada `2*rim+2` bloques solo donde r >= 1.8. En una pared nace en un cráter de roca rota con borde de `shroomlight`/`magma_block` y fauces de carne (`nether_wart_block` y `crimson_hyphae`) para que parezca que revienta la roca.

**Demonio alado** (`ambient.demon`, ~40 piezas): se define en coordenadas locales (lado, arriba, adelante) con una función `frame(pos, facing, s)` que lleva a mundo y permite escalar y girar. Cuerpo = ~25 cápsulas (`parts`), piel con rampa flesh (negro a naranja); alas = membranas `u,v` con borde oscuro y vena central; dedos de ala, garras, cuernos, orejas, colmillos y pinchos con `solid` (tubo macizo, radio mínimo 0.62 para que no desaparezca); ojos de `shroomlight`. Todo escala con `s`, así que un mismo demonio sirve para perchas pequeñas y para planos lejanos.

**Calavera gigante / máscara** (`ambient.giant_skull`, `walls.skull`): masa de cráneo + pómulos + mandíbula, cuencas con `carve`, hueso con rampa (`bone`), dientes en dos filas de longitudes alternas, `shroomlight` tras las cuencas. En `organic_details.png` las calaveras (arriba izq. y abajo izq.) y el demonio rojo (arriba der.) son lo que mejor se lee del conjunto.

**Titán con cuernos de carnero** (`titan.py`): cuerpo en un solo `Field`, cabeza con hocico, mandíbula abierta, cuencas; piel con 3 capas de reglas: rampa por luz, calor desde abajo (mezcla por altura y normal inversa), costuras y grietas por ruido (`abs(fbm-0.5) < 0.011` da vetas finas); ojos = bola `shroomlight` + `ochre_froglight` + pupila vertical negra; boca = elipsoide con `shroomlight/magma_block/orange_stained_glass`; cuernos = tubo en espiral sobre plano frontal con anillos (`1+0.13*sin`), color por `wave[idx]`. Cadenas gigantes: eslabones ovales alternos a 90 grados sobre una catenaria; collares: aro de `polished_blackstone` con tachuelas de `gilded_blackstone`.

**Figura alada original** (`walls.overlord`, "Guardián de Hierro"): se pinta como relieve 2D en una pared (profundidad `d` por capa), de atrás hacia delante: sol radial, alas (plumas largas con filas de coberteras y borde plateado), túnica, peto, brazos, hombreras, espada, capucha sin rostro con una sola ranura brillante, corona de cuernos. Ventajas: control total de la silueta y coste bajo. Límite: solo se ve de frente; para 3D completo usa SDF.

**Armadura/placas**: polígonos pintados (`plate`) con borde oscuro, relieve de +1/+2 en el centro y degradado por altura; no uses SDF para placas finas.

## 3. Primitivas nuevas

| Función | Uso |
|---|---|
| `spine(pts, radii, squash, fold)` | torsos, cuellos, colas, cuernos, tela; guarda u (arco) y v (ángulo) para pintar |
| `limb(a, b, ra, belly, rb, at, off)` | miembro con vientre muscular desplazado |
| `triangles(tris, 0.9, uv=...)` | membranas sin agujeros |
| `leaf(a, b, width, normal)` | plumas, placas, aletas |
| `stamp(c, r, region)` | pupilas y marcas sin cambiar la forma |
| `carve(c, r, k)` | resta suave |
| `displace(..., stretch=None)` | ruido alargado siguiendo la curva |

## 4. Orden de escritura

1. Masas grandes (cuerpo) con `put(..., skip=True)`.
2. Detalles finos que deben ganar a la piel (ojos, dientes, garras, pinchos) después.
3. Alas/membranas antes que el cuerpo si las raíces deben quedar tapadas por él (en `ambient.demon` se escriben primero).
4. Anti-spawn al final y reexportar.
5. `skip=True` significa "no pisar celdas de otra pieza" (primer escritor gana); dentro de la misma pieza el último escritor gana.
