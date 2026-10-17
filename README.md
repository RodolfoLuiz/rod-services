# rod-services

Serviços de backend do cluster de casa, numa única workspace Rust:

| Serviço | Papel |
|---|---|
| `rod-auth` | Camada de identidade sobre o Keycloak: usuários, dispositivos, permissões |
| `rod-ai` | Inferência genérica de modelos (OCR e qualquer modelo futuro), acionada por mensagens |
| `rod-worker` | Sincronização genérica com o app (supermercado e fluxos futuros) |

O plano completo de construção está em [PLAN.md](PLAN.md).

```sh
docker compose -f docker-compose.dev.yaml up -d
cargo test --workspace
```
