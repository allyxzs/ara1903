<p align="center"><img src="assets/demo.gif" alt="ARA 1903 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1903 logo" width="120"></p>

# ARA 1903 — Laboratorio de Escalado de Recetas

**Escala cualquier receta por porciones, con conversión honesta de unidades y porcentajes de panadero.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1903/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1903 escala una receta de sus porciones base al objetivo: cada ingrediente se multiplica por el factor exacto, se convierte entre g/kg, ml/l, taza/cucharada/cucharadita y unidades, y se muestra en una unidad sensata más una cantidad práctica redondeada (huevos a la mitad más cercana). Cuando hay harina, añade porcentajes de panadero y totaliza masa, volumen y conteo por separado.

- Pila de tazas medidoras con niveles por ingrediente
- Factor de escala exacto, cantidades por porción, redondeo práctico
- Conversión g/kg · ml/l · taza/cucharada/cucharadita · unidades
- Porcentajes de panadero cuando hay harina
- Trilingüe EN (predeterminado) / PT / ES, CLI + API JSON local, cero crates

## Interfaz

![ARA 1903](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1903 demo
./bin/ara1903 scale exemplo/receita.json
./bin/ara1903 grafico assets/grafico.svg
./bin/ara1903 serve   # http://127.0.0.1:19030
make check
```

## Demo determinista

```text
ARA 1903 — Recipe Scaler Lab (demo, 2026-12-18)
Bolo de cenoura · 4 -> 10 servings · factor x2.5
farinha de trigo   200 g -> 500 g (practical 500) · 500 g · baker 100% · per serving 50 g
acucar             1 cup -> 2.5 cup (practical 2.5) · 600 ml · per serving 60 ml
cenoura            250 g -> 625 g (practical 625) · 625 g · baker 125% · per serving 62.5 g
ovos               2 un -> 5 un (practical 5) · 5 un · per serving 0.5 un
oleo               120 ml -> 300 ml (practical 300) · 300 ml · per serving 30 ml
fermento           1 tbsp -> 2.5 tbsp (practical 2.5) · 37.5 ml · per serving 3.75 ml
leite              0.5 l -> 1.25 l (practical 1.25) · 1250 ml · per serving 125 ml
sal                1 tsp -> 2.5 tsp (practical 2.5) · 12.5 ml · per serving 1.25 ml
totals: mass 1125 g · volume 2200 ml · count 5 un
```

## Ejemplo de entrada

[`exemplo/receita.json`](exemplo/receita.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente sin conexión.

## API local

| Método | Ruta | Descripción |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1903","porta":19030}` — comprobación de salud |
| GET | `/api/demo` | resumen de la demo determinista |
| POST | `/api/scale` | análisis principal (cuerpo JSON) |

## Pruebas

```bash
make check
```

## Privacidad

Local-first: el servidor escucha solo en `127.0.0.1:19030`, sin red externa, sin CDN, sin telemetría. Tus datos nunca salen de tu máquina.

## Límites honestos

Límites honestos: escalar linealmente es aritmética, no juicio culinario: la sal, la levadura, las especias y los tiempos de cocción no siempre escalan linealmente, y las tazas varían según la densidad, que esta herramienta no modela. No da consejos de nutrición ni seguridad alimentaria; prueba, revisa temperaturas y sigue recetas confiables en los pasos críticos.

## Licencia

MIT — Copyright (c) 2026 allyxzs. Ver [LICENSE](LICENSE).
