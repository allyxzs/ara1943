# ara1943 · Seed to Plate Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Un cuaderno de cata para semillas guardadas: germinación, sabor, guardar o renovar.**

## Qué hace

Puntúa un lote de semillas por germinación y sabor, envejece la germinación tras la vida útil, calcula semillas viables, cuánto sembrar para las plantas deseadas (con margen), reserva para compartir y veredicto guardar/renovar/reemplazar.

## Demo (determinista, sin conexión)

```bash
./bin/ara1943 demo
./bin/ara1943 seeds exemplo/seeds.json
```

```json
{
  "variety": "tomato",
  "adjusted_germination_pct": 88,
  "viable_seeds": 211,
  "sow_seeds": 17,
  "reserve_seeds": 194,
  "overall_score": 8.9,
  "storage_years_left": 4,
  "verdict": "keep and share",
  "warnings": [
    "great_taste",
    "share_surplus"
  ]
}
```

![Captura de pantalla](assets/print.png)

Gráfico generado por la propia herramienta (`./bin/ara1943 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Cómo ejecutarlo

```bash
./bin/ara1943 serve        # http://127.0.0.1:19430
./bin/ara1943 --version
make check
```

Luego abre la dirección impresa (solo 127.0.0.1). La interfaz es trilingüe: inglés por defecto, con selector PT/ES y preferencia guardada.

## API local

| Endpoint | Descripción |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1943","porta":19430}` |
| `GET /api/demo` | resultado determinista de la demo |
| `POST /api/seeds` | cálculo principal, cuerpo JSON como `exemplo/seeds.json` |

Todos los endpoints son JSON local; nada sale de tu máquina.

## Pruebas

```bash
make check
```

Las pruebas cubren los cálculos centrales, validación, determinismo del gráfico, la página trilingüe (mismas claves i18n en EN/PT/ES) y los tres README.

## Privacidad

Local-first: escucha solo en 127.0.0.1, cero dependencias, sin CDN, sin telemetría, sin red externa.

## Límites honestos

Las vidas útiles y la curva de envejecimiento son estimaciones fijas; la viabilidad real depende del secado y guardado. Haz una prueba de germinación en papel húmedo antes de sembrar todo un bancal y respeta las reglas locales.

## Licencia

MIT — ver [LICENSE](LICENSE). Parte de la familia ARA (allyxzs).
