---
name: mirror-decor-verify
description: Verificar una decoración de Mirror antes de entregarla o después de pegarla - comprobaciones del diseño y comparación del .schematic contra el mundo real (server/world). Úsala siempre antes de dar comandos de pegado, cuando el usuario diga "revisa", "¿se pegó bien?", "está desplazado", o al comprobar que un cambio ya está en el mundo.
---

# Verificar sin engañarse

Una afirmación sin comprobar es el fallo más repetido de esta sesión ("el schematic refleja los cambios", "el fix funciona en el mundo"). Comprueba o di que no lo has probado.

## Antes de entregar (en el archivo)
- Pasillos planos y sin huecos; sin restos sueltos ni bloques flotantes por error; simetría si debe haberla; sin desniveles de 1.
- Mira la maqueta de la zona cambiada, planta incluida (`mirror-decor-preview`).
- Cuenta bloques y tamaño del archivo exportado y compáralos con la versión anterior (qué cambió de verdad).

## Después de pegar (en el mundo)
Lee el disco, no la memoria del servidor: pide al usuario `save-all` en la consola antes (los chunks se guardan con retraso y una lectura vieja da "0%" falsos).

```bash
# OURANIX = raíz de este repo (con ./setup.sh ya ejecutado)
cd <carpeta-del-servidor-Mirror>
"$OURANIX/.venv/bin/python" -I "$OURANIX"/.claude/skills/mirror-decor-verify/scripts/check_paste.py \
  <pieza>.schematic <X> <Y> <Z> --search 3 [--xz]   # X Y Z de origenes.txt
```
- Da % de ids y de id+data de las celdas no-aire. ~95-100%: pegado. Menos: algo la pisó después (otra pieza, granjas) o está desplazado.
- `--search N` busca el desplazamiento que mejor encaja (-N..N en Y; con `--xz` también X/Z). Sirve para detectar piezas pegadas a otra altura.
- ~0% sin desplazamiento que mejore: seguramente aún no se pegó.
- Avisa de columnas en chunks no generados: no cuentan.

## Al informar
Di qué comprobaste (archivo, mundo en disco, en el juego) y qué no. "Cargado en Litematica/juego" solo si el usuario lo confirmó.
