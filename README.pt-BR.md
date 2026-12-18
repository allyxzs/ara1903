<p align="center"><img src="assets/demo.gif" alt="ARA 1903 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1903 logo" width="120"></p>

# ARA 1903 — Laboratório de Escala de Receitas

**Escale qualquer receita por porções, com conversão honesta de unidades e percentuais de padeiro.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1903/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1903 escala uma receita das porções base para o alvo: cada ingrediente é multiplicado pelo fator exato, convertido entre g/kg, ml/l, xícara/colher/chá e unidades, e mostrado numa unidade sensata mais uma quantidade prática arredondada (ovos à metade mais próxima). Quando há farinha, adiciona percentuais de padeiro e totaliza massa, volume e contagem separadamente.

- Pilha de copos medidores com níveis por ingrediente
- Fator de escala exato, quantidades por porção, arredondamento prático
- Conversão g/kg · ml/l · xícara/colher/chá · unidades
- Percentuais de padeiro quando há farinha
- Trilíngue EN (padrão) / PT / ES, CLI + API JSON local, zero crates

## Interface

![ARA 1903](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1903 demo
./bin/ara1903 scale exemplo/receita.json
./bin/ara1903 grafico assets/grafico.svg
./bin/ara1903 serve   # http://127.0.0.1:19030
make check
```

## Demo determinística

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

## Exemplo de entrada

[`exemplo/receita.json`](exemplo/receita.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Método | Rota | Descrição |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1903","porta":19030}` — verificação de saúde |
| GET | `/api/demo` | resumo da demo determinística |
| POST | `/api/scale` | análise principal (corpo JSON) |

## Testes

```bash
make check
```

## Privacidade

Local-first: o servidor escuta só em `127.0.0.1:19030`, sem rede externa, sem CDN, sem telemetria. Seus dados nunca saem da sua máquina.

## Limites honestos

Limites honestos: escalar linearmente é aritmética, não juízo culinário — sal, fermento, especiarias e tempos de cozimento nem sempre escalam linearmente, e medidas em xícara variam com a densidade, que esta ferramenta não modela. Não dá conselhos de nutrição ou segurança alimentar; prove, confira temperaturas e siga receitas confiáveis nos passos críticos.

## Licença

MIT — Copyright (c) 2026 allyxzs. Veja [LICENSE](LICENSE).
