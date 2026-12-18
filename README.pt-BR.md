# ARA 1939 — Caderno de Compostagem da Cozinha

[English](README.md) · [Español](README.es.md)

![demo](assets/demo.gif)

<img src="assets/logo.svg" width="96" alt="ARA 1939 logo">

**Camadas na composteira, equilíbrio na página.**

![print](assets/print.png)

## O que faz

Caderno local de aparas de cozinha e equilíbrio da compostagem: registre verdes, marrons e neutros por peso, estime a relação carbono-nitrogênio, receba os quilos exatos de verdes ou marrons para mirar perto de 30:1 e sinalize itens que devem ficar fora da composteira doméstica.

- Estimativa de C:N por um modelo simples e documentado (verdes 15:1, marrons 60:1).
- Quilos exatos a adicionar para atingir a meta 30:1, resolvidos algebricamente.
- Verificação de itens a evitar — carne, laticínios, óleos e ossos — em três idiomas.

## Demo (offline, determinística)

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

## Entrada de exemplo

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

## Gráfico gerado pelo próprio código

![grafico](assets/grafico.svg)

## Como rodar

```sh
./bin/ara1939 demo
./bin/ara1939 balance exemplo/scraps.json
./bin/ara1939 grafico assets/grafico.svg
./bin/ara1939 serve   # http://127.0.0.1:19390
make check
```

## API local

| Rota | Descrição |
|---|---|
| `GET /` | Interface web trilíngue (EN/PT/ES) |
| `GET /api/health` | JSON de saúde |
| `GET /api/demo` | JSON da demo determinística |
| `POST /api/balance` | Roda o planejador no seu JSON |

## Testes

A suíte de testes cobre o núcleo, a interface trilíngue (dicionários EN/PT/ES com as mesmas chaves, seletor de idioma salvo em `localStorage`, inglês por padrão) e os três READMEs linkados entre si.

## Privacidade

Tudo roda localmente, só em `127.0.0.1`. Sem contas, sem telemetria, sem rede externa, sem dependências além da biblioteca padrão. Seus dados nunca saem da sua máquina.

## Limites honestos

Os números de C:N vêm de um modelo simplificado de duas relações, não de análise laboratorial; relações reais variam por material e umidade. Siga as orientações locais de compostagem, mantenha carne e laticínios fora da composteira doméstica e lave as mãos após manusear o composto.

## Licença

MIT © 2026 allyxzs. Veja [LICENSE](LICENSE).
