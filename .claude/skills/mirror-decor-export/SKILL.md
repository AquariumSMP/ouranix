---
name: mirror-decor-export
description: Exportar una decoración del servidor Mirror (Minecraft 1.12.2) a .schematic para WorldEdit y a .litematic para Litematica, con la lista de orígenes. Úsala cuando haya que generar, regenerar o corregir un archivo de pegado (isla, muralla, cementerio, suelo, estatuas, altar, techos), pasar bloques a ids de 1.12, o el usuario diga "exporta", "regenera", "schematic", "litematic".
---

# De script a archivo pegable (1.12.2)

Todo en `decoracion/` (rutas relativas a la carpeta del servidor Mirror, que no está en este repo). Ejemplos canónicos: `pano/isla.py` (voxels -> litematic + schematic), `pano/exportar.py` (todo a .litematic + `origenes.txt`), `pano/to112.py` (kit `mcbuild` -> .schematic MCEdit).

## Modelo
- Un dict `V[(x,y,z)] = (id, data)` con ids de 1.12 (`(98,1)` ladrillo musgoso, `(44,5)` losa de ladrillo...). El kit `.claude/skills/minecraft-build-design/scripts/mcbuild` (de este repo) da `nbt`.
- `.schematic` MCEdit (`Blocks`, `Data`, índice `(y*L+z)*W+x`) para `//schem load <nombre>` + `//paste` en `server/schematics`.
- `.litematic` de Litematica 1.12.2: `MinecraftDataVersion 1343`, `Version 4`; `exportar.py::state(id,data)` traduce a nombre+propiedades.

## Reglas que costaron bugs
1. **Bloque sin traducir = fallar** (`KeyError`), nunca caer a un valor por defecto: pasó con la paleta de la isla. Añade el id a `state()`/`PLAIN` y a `to112.py` a la vez.
2. **Quita las celdas de aire** antes de escribir (`ids != 0`), o el palette peta y se pisa el terreno al pegar.
3. **Recorta al contenido** y guarda el origen del recorte: `origen = base + mínimo del recorte`. Ese origen va a `origenes.txt`; sin él nadie sabe dónde pegar (sin él una pieza puede acabar desplazada en Y).
4. Deja asserts de forma (altura máxima, simetría si la pieza es simétrica) y relee el archivo escrito (`exportar.py::write` ya comprueba índices del palette).
5. **Nada de tronco con corteza en las 6 caras** (`17:12`-`17:15`, `162:12`-`162:13`, `axis=none`): en 1.12.2 no se consigue en survival (`*_wood` llegó en 1.13). Usa siempre tronco normal con eje: `17:0`-`3` vertical, `+4` este-oeste, `+8` norte-sur; una rama lleva el eje de su dirección dominante.
6. Pieza que lleva mobs cerca (p. ej. una granja): solo losas, alfombra y vidrio donde el suelo no deba permitir spawn; la regla de 1.12 la comprueba el script, no el kit (`project.toml`: `spawnproof=false`).
7. Si cambia el pegado de una pieza que se solapa con otra (suelo vs cementerio/altar), recorta lo que ocupa la otra antes de exportar, como hace `exportar.py`.

## Entrega
Copia los .litematic a `schematics/<deco>` de la instancia 1.12.2 del launcher (u otra subcarpeta) y los .schematic a `server/schematics`. Da los comandos de pegado y el origen de cada archivo. Verifica con `mirror-decor-verify` antes de decir que está listo.
