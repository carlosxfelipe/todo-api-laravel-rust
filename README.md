<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## Todo API (Laravel for Rust)

API REST de gerenciamento de tarefas (**Todo API**) construída com **Laravel for Rust**, banco **SQLite** e documentação interativa via **Scalar** + **OpenAPI 3.1.0**.

## Documentação interativa com Scalar

Um dos destaques deste projeto é a camada própria de integração com o **Scalar API Reference** em [`src/support/scalar.rs`](src/support/scalar.rs), criada para oferecer uma UI de documentação segura, configurável e desacoplada das rotas web/Inertia:

- **Configuração tipada (`ScalarConfig`)**: suporte a 14 temas (`Theme`: `default`, `fastify`, `moon`, `purple`, `solarized`, `bluePlanet`, `deepSpace`, `saturn`, `kepler`, `elysiajs`, `mars`, `laserwave`, `alternate`, `none`), layouts (`modern` / `classic`), `dark_mode`, `show_sidebar`, `proxy_url`, `custom_css`, `search_hot_key` e `metadata`.
- **Subresource Integrity (SRI) por padrão**: o bundle `@scalar/api-reference@1.76.0` é carregado com `integrity` (`sha384-...`) e `crossorigin="anonymous"` vinculados à URL padrão da CDN (e ignora hashes customizados se nenhuma `script_url` própria for informada, evitando bloqueios no navegador).
- **Escape seguro de HTML**: título, URL do spec, URLs de script, hash SRI e opções JSON em `data-configuration` passam por escape explícito de caracteres HTML.
- **Headers de segurança na resposta**:
  - `Content-Security-Policy` gerada automaticamente a partir da origem do `script_url` (com suporte a modo `Report-Only` via `csp_report_only` ou política customizada/desabilitada via `Csp`).
  - `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY` e `Referrer-Policy: no-referrer`.
- **Especificação OpenAPI 3.1.0 versionada**: servida em `/api/v1/openapi.json` por [`src/http/handlers/docs.rs`](src/http/handlers/docs.rs), com `servers` apontando para `/api/v1`, enquanto `/docs` redireciona (`302`) para `/api/v1/docs`.

## Pré-requisitos

- **Rust** `>= 1.99` ([rustup](https://rustup.rs))
- **Node.js** `^22.18.0 || ^24.11.0 || >=26.0.0` (para assets do frontend Inertia/Vite)
- **Laravel CLI** *(opcional, recomendada)*:

```bash
curl -fsSL https://laravel.com/install.sh | sh
```

> Caso não tenha a CLI `laravel` instalada, substitua `laravel <comando>` por `cargo run -- <comando>`.

## Como rodar após clonar

1. **Configure as variáveis de ambiente** (o `.env.example` já vem pré-configurado para SQLite em `storage/app/database.sqlite`):

```bash
cp .env.example .env
laravel key:generate
```

2. **Instale as dependências do frontend**:

```bash
npm install
```

3. **Execute as migrations e popule o banco com os dados iniciais**:

```bash
laravel migrate
laravel db:seed
```

4. **Inicie a aplicação**:

- **Modo desenvolvimento completo** (servidor HTTP, queue worker e Vite com hot-reload):

```bash
laravel dev
```

- **Apenas servidor HTTP/API** (compile os assets do frontend antes se for acessar `/`):

```bash
npm run build
cargo run
```

Com a aplicação em execução:

- **Frontend (Inertia + React)**: `http://localhost:8000/`
- **Documentação interativa (Scalar)**: `http://localhost:8000/api/v1/docs` (ou `http://localhost:8000/docs`)
- **OpenAPI JSON**: `http://localhost:8000/api/v1/openapi.json`

## Rotas disponíveis

### Documentação (Scalar & OpenAPI)

| Método | Rota | Descrição |
| --- | --- | --- |
| `GET` | `/docs` | Redireciona (`302`) para `/api/v1/docs` |
| `GET` | `/api/v1/docs` | Interface interativa do Scalar |
| `GET` | `/api/v1/openapi.json` | Especificação OpenAPI `3.1.0` da v1 |

### API v1 (`/api/v1`)

| Método | Rota | Descrição |
| --- | --- | --- |
| `GET` | `/api/v1/version` | Retorna a versão do Laravel for Rust |
| `GET` | `/api/v1/todos` | Lista todos os itens (filtros opcionais: `done`, `priority`) |
| `POST` | `/api/v1/todos` | Cria um novo item (`title` 3–255 chars; `priority` opcional: `low`, `normal`, `high`) |
| `GET` | `/api/v1/todos/{todo}` | Busca um item pelo ID |
| `PUT` | `/api/v1/todos/{todo}` | Substitui um item completo (`title`, `priority`, `done`) |
| `PATCH` | `/api/v1/todos/{todo}` | Atualiza parcialmente um item (`title`, `priority`, `done`) |
| `DELETE` | `/api/v1/todos/{todo}` | Remove um item (`204 No Content`) |

### Web & Sistema

| Método | Rota | Descrição |
| --- | --- | --- |
| `GET` | `/` | Frontend do Todo App (Inertia + React + Tailwind) |
| `GET` | `/up` | Health check da aplicação |

## Testes e verificação

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Licença

Este projeto é open-source sob a licença [MIT](LICENSE.md).
