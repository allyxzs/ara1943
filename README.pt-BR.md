# ara1943 · Seed to Plate Notebook

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="logo">

**Um caderno de degustação para sementes guardadas: germinação, sabor, manter ou renovar.**

## O que faz

Pontua um lote de sementes guardadas por germinação e sabor, envelhece a germinação após a validade da variedade, calcula sementes viáveis, quanto semear para as plantas desejadas (com margem), reserva para compartilhar e um veredito manter/renovar/substituir.

## Demo (determinística, offline)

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

![Captura de tela](assets/print.png)

Gráfico gerado pela própria ferramenta (`./bin/ara1943 grafico assets/grafico.svg`):

![grafico](assets/grafico.svg)

## Como rodar

```bash
./bin/ara1943 serve        # http://127.0.0.1:19430
./bin/ara1943 --version
make check
```

Depois abra o endereço impresso (só 127.0.0.1). A interface é trilíngue: inglês por padrão, com seletor PT/ES e preferência salva.

## API local

| Endpoint | Descrição |
|---|---|
| `GET /api/health` | `{"ok":true,"agente":"ara1943","porta":19430}` |
| `GET /api/demo` | resultado determinístico da demo |
| `POST /api/seeds` | cálculo principal, corpo JSON como `exemplo/seeds.json` |

Todos os endpoints são JSON local; nada sai da sua máquina.

## Testes

```bash
make check
```

Os testes cobrem os cálculos centrais, validação, determinismo do gráfico, a página trilíngue (mesmas chaves i18n em EN/PT/ES) e os três READMEs.

## Privacidade

Local-first: escuta só em 127.0.0.1, zero dependências, sem CDN, sem telemetria, sem rede externa.

## Limites honestos

Validades e a curva de envelhecimento são estimativas fixas de caderno; a viabilidade real depende da secagem e do armazenamento. Faça um teste de germinação em papel úmido antes de semear um canteiro inteiro e respeite as regras locais de sementes.

## Licença

MIT — veja [LICENSE](LICENSE). Parte da família ARA (allyxzs).
