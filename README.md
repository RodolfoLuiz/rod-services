# rod-services

[![ci](https://github.com/RodolfoLuiz/rod-services/actions/workflows/ci.yaml/badge.svg)](https://github.com/RodolfoLuiz/rod-services/actions/workflows/ci.yaml)
![Rust 1.98](https://img.shields.io/badge/rust-1.98-orange?logo=rust)
![status](https://img.shields.io/badge/status-em%20constru%C3%A7%C3%A3o-yellow)

Backend em Rust dos meus apps pessoais, rodando num **cluster Kubernetes caseiro** de três Raspberry Pi 4 com Talos Linux. É um monorepo: uma workspace Cargo com os serviços e as bibliotecas que eles compartilham.

O primeiro cliente é o **rod-supermarket**, um app de celular (Flutter + Rust) para acompanhar quanto se gasta no supermercado. Você fotografa o cupom fiscal, o cluster lê o cupom com OCR, separa os itens e devolve tudo estruturado para o app montar históricos e gráficos, inclusive comparando com a inflação oficial.

## Por que existe

- **Dados em casa.** Fotos de cupons e histórico de compras ficam no meu hardware, não num SaaS.
- **Offline-first.** O app funciona sem rede; o backend só entra quando o celular sincroniza.
- **Aprender fazendo.** Mensageria com garantias de entrega, autenticação na borda, inferência de modelos em ARM, tudo com o mínimo de peças.

## Arquitetura

```mermaid
flowchart TD
    app["📱 App (Flutter + Rust)<br/>SQLite local, outbox + cursor"]
    kc["Keycloak<br/>login, sessões, papéis"]
    edge["Istio ingress gateway<br/>valida o JWT · exige aud + papel flow:&lt;fluxo&gt;"]
    worker["rod-supermarket-worker<br/>regra de negócio, schema próprio no Postgres"]
    ai["rod-ai (interno)<br/>inferência genérica: OCR, …"]
    pg[("Postgres")]
    s3[("MinIO<br/>mídia e modelos")]
    nats{{"NATS JetStream"}}

    app -- "login (PKCE), no 1º sync" --> kc
    app -- "HTTPS + Bearer" --> edge
    edge --> worker
    worker --> pg
    worker --> s3
    worker <-- "contratos genéricos" --> nats
    nats <--> ai
    ai --> s3
```

**Caminho de um cupom fiscal:**

1. O app envia as fotos com o token do Keycloak.
2. O gateway valida o token; sem o papel do fluxo, a requisição nem chega ao serviço.
3. O worker revalida o token, grava a mídia no MinIO e, **na mesma transação**, registra o item e uma mensagem na *outbox*.
4. A outbox publica um pedido de inferência no NATS, com URLs pré-assinadas da mídia.
5. O `rod-ai` roda o modelo e publica o resultado.
6. O worker transforma o texto em itens e grava o recibo e o *change log*.
7. O app busca as mudanças pelo cursor, recebe o recibo pronto e apaga a mídia local.

**Princípios:**

- **Sem serviço de autenticação próprio.** Keycloak diz quem é você; o Istio confere o token na borda; o worker confere de novo (defesa em profundidade).
- **Um worker por negócio**, todos sobre o mesmo núcleo genérico (`rod-worker-core`).
- **`rod-ai` não conhece negócio**: recebe uma tarefa genérica, roda o modelo e devolve o resultado. Não tem rota pública.
- **Atomicidade no banco.** Toda escrita é condicional (CAS) e transacional; outbox e inbox garantem que nenhuma mensagem se perde ou é processada duas vezes.

## Estrutura

```
rod-services/
├── crates/
│   ├── rod-contracts/     tipos de mensagem e de API (serde, sem I/O)
│   ├── rod-messaging/     traits Publisher/Consumer + NATS + implementação em memória
│   ├── rod-jwt/           validação do JWT do Keycloak + extractor axum
│   ├── rod-worker-core/   uploads, changes, outbox, inbox e mídia de qualquer worker
│   └── rod-telemetry/     logs (texto ou JSON) e, depois, traces OTLP
├── services/
│   ├── rod-ai/                  inferência genérica
│   └── rod-supermarket-worker/  fluxo do supermercado
├── docker/                Dockerfile único + init do Postgres local
└── docker-compose.dev.yaml
```

Regra de ouro: **serviço não depende de serviço**, só de crates em `crates/`.

## Rodando localmente

Pré-requisitos: [rustup](https://rustup.rs) (a versão do Rust vem do `rust-toolchain.toml`) e Docker com Compose.

```sh
# NATS, Postgres e MinIO
docker compose -f docker-compose.dev.yaml up -d

# worker do supermercado
DATABASE_URL=postgres://rod_supermarket_worker:rod_supermarket_worker@localhost/apps \
  cargo run -p rod-supermarket-worker

# rod-ai (noutro terminal, outra porta)
HTTP_ADDR=0.0.0.0:8081 cargo run -p rod-ai
```

```sh
curl -i localhost:8080/healthz   # processo vivo
curl -i localhost:8080/readyz    # pronto para tráfego (checa o Postgres)
```

| Variável | Padrão | Uso |
|---|---|---|
| `DATABASE_URL` | — (obrigatória no worker) | conexão com o Postgres |
| `HTTP_ADDR` | `0.0.0.0:8080` | endereço do servidor HTTP |
| `RUST_LOG` | `info` | filtro de logs (ex.: `rod_worker_core=debug`) |
| `LOG_FORMAT` | texto | `json` para logs estruturados |

Keycloak local, para testar autenticação: `docker compose -f docker-compose.dev.yaml --profile auth up -d` (console em `localhost:8180`).

> As senhas do compose e do `postgres-init.sql` são só para desenvolvimento local. No cluster, as credenciais vêm de Secrets gerados pela plataforma.

**Checagens do CI**, para rodar antes de abrir PR:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Deploy

As imagens são construídas pelo `docker/Dockerfile` (um só, parametrizado por `SERVICE`), para `aarch64`, e rodam como não-root em imagens distroless. O workflow `deliver.yaml` reaproveita o pipeline de entrega da plataforma do cluster, que constrói, publica no registry interno e aplica via Terraform.

## Roadmap

- [x] **F0 — Fundação:** telemetria, config por ambiente, `/healthz` e `/readyz`, desligamento gracioso, ambiente local
- [ ] **F1 — Contratos:** tipos de inferência e de sincronização, com testes de ida e volta
- [ ] **F2 — Mensageria:** NATS com TLS, deduplicação por `Nats-Msg-Id`, retentativas e DLQ
- [ ] **F3 — rod-jwt:** JWKS do Keycloak, validação de audience e papéis
- [ ] **F4 — Worker do supermercado:** uploads, outbox, inbox e change log (ainda sem IA)
- [ ] **F5 — rod-ai:** registro de tarefas, modelos versionados no MinIO, OCR medido no Pi
- [ ] **F6 — Parser:** texto do OCR → itens, validado com cupons reais
- [ ] **F7 — Deploy:** entrega pelo pipeline do cluster, traces de ponta a ponta no Jaeger
- [ ] **F8 — App real:** foto no celular → processada no cluster → gráfico no app, sem mock

**Depois:**

- [ ] **Ofertas:** acompanhar preços e promoções dos produtos que compro (supermercados locais, Mercado Livre, Amazon) e avisar no celular
- [ ] **Login com Google** via Keycloak, quando houver um domínio próprio
