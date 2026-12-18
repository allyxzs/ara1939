# ARA 1939 — Cuaderno de Compostaje de Cocina

[English](README.md) · [Português](README.pt-BR.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1939 logo">

**Capas en la compostera, equilibrio en la página.**

![print](assets/print.png)

## Qué hace

Cuaderno local de recortes de cocina y equilibrio del compostaje: registra verdes, marrones y neutros por peso, estima la relación carbono-nitrógeno, recibe los kilos exactos de verdes o marrones para apuntar cerca de 30:1 y marca lo que debe quedar fuera de la compostera doméstica.

- Estimación de C:N con un modelo simple y documentado (verdes 15:1, marrones 60:1).
- Kilos exactos a añadir para alcanzar la meta 30:1, resueltos algebraicamente.
- Verificación de elementos a evitar — carne, lácteos, aceites y huesos — en tres idiomas.

## Demo (sin conexión, determinista)

```console
$ ./bin/ara1939 demo
ARA 1939 — Compost Kitchen Notebook (demo, 2026-12-18)
- Vegetable peels          2.4 kg  green
- Dry leaves               2.2 kg  brown
- Grass clippings          1.8 kg  green
- Shredded cardboard       1.2 kg  brown
- Coffee grounds           0.8 kg  green
- Meat scraps              0.5 kg  avoid
- Eggshells                0.3 kg  neutral
C:N 33.2:1 · greens 5.0 kg · browns 3.4 kg · add 1.80 kg of green to reach 30:1
```

## Entrada de ejemplo

`exemplo/scraps.json`:

```json
{
  "scraps": [
    {
      "name": "Vegetable peels",
      "kind": "green",
      "kg": 2.0
    },
    {
      "name": "Dry leaves",
      "kind": "brown",
      "kg": 2.5
    },
    {
      "name": "Coffee grounds",
      "kind": "green",
      "kg": 0.5
    }
  ]
}
```

## Gráfico generado por el propio código

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```sh
./bin/ara1939 demo
./bin/ara1939 balance exemplo/scraps.json
./bin/ara1939 grafico assets/grafico.svg
./bin/ara1939 serve   # http://127.0.0.1:19390
make check
```

## API local

| Ruta | Descripción |
|---|---|
| `GET /` | Interfaz web trilingüe (EN/PT/ES) |
| `GET /api/health` | JSON de estado |
| `GET /api/demo` | JSON de la demo determinista |
| `POST /api/balance` | Ejecuta el planificador con tu JSON |

## Pruebas

La suite de pruebas cubre el núcleo, la interfaz trilingüe (diccionarios EN/PT/ES con las mismas claves, selector de idioma guardado en `localStorage`, inglés por defecto) y los tres README enlazados entre sí.

## Privacidad

Todo se ejecuta localmente, solo en `127.0.0.1`. Sin cuentas, sin telemetría, sin red externa, sin dependencias más allá de la biblioteca estándar. Tus datos nunca salen de tu máquina.

## Límites honestos

Las cifras de C:N vienen de un modelo simplificado de dos relaciones, no de un análisis de laboratorio; las relaciones reales varían según el material y la humedad. Sigue las indicaciones locales de compostaje, mantén carne y lácteos fuera de la compostera doméstica y lávate las manos tras manipular el compost.

## Licencia

MIT © 2026 allyxzs. Consulta [LICENSE](LICENSE).
