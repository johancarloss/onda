# ONDA

Player de música leve, com interface interativa no terminal.

> **Status:** esqueleto inicial. A arquitetura abaixo é uma proposta; as decisões em aberto
> estão em [`docs/open-questions.md`](docs/open-questions.md).

## Por quê

Os players atuais são pesados. Queremos abrir `onda` no terminal, navegar pelas músicas e ouvir,
gastando poucos recursos.

## Proposta

| Parte | Tecnologia | Papel |
|---|---|---|
| [`player/`](player) | Rust + ratatui | Interface no terminal e, depois, reprodução do áudio |
| [`server/`](server) | Go | API, catálogo e streaming |

## Rodando

Requisitos: Rust 1.95+ e Go 1.27+.

```bash
# API em http://127.0.0.1:8080
cd server && go run ./cmd/onda-server

# Interface (q ou Esc para sair)
cd player && cargo run
```

Hoje a interface mostra só uma tela de exemplo: ainda não toca música nem conversa com a API.

## Testes

```bash
cd server && go vet ./... && go test ./...
cd player && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

## Fluxo de trabalho

`feature/<escopo>/<descrição>` → PR para `develop` → release para `main`.
Commits no formato `tipo(escopo): descrição`.
