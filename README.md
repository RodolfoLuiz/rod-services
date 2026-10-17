# rod-services

Serviços de backend do cluster de casa, numa única workspace Rust. A autenticação fica no Keycloak e no gateway do Istio, sem serviço próprio.

| Serviço | Papel |
|---|---|
| `rod-ai` | Inferência genérica de modelos (OCR e qualquer modelo futuro), acionada por mensagens |
| `rod-supermarket-worker` | Sincronização do fluxo de supermercado com o app (um worker por negócio) |

O plano completo de construção está em [PLAN.md](PLAN.md).

```sh
docker compose -f docker-compose.dev.yaml up -d
cargo test --workspace
```
