# Insighta CLI

Installable command-line client for Insighta Labs+.

## Install

```bash
cargo install --path .
```

After installation, the global command is:

```bash
insighta
```

## Configuration

The CLI uses this API URL by default:

```text
http://localhost:3000
```

Override it with:

```bash
insighta --api-url https://your-backend.example.com profiles list
```

or:

```bash
INSIGHTA_API_URL=https://your-backend.example.com insighta profiles list
```

Credentials are stored at:

```text
~/.insighta/credentials.json
```

## Commands

```bash
insighta login
insighta logout
insighta whoami
insighta profiles list
insighta profiles list --gender male
insighta profiles list --country NG --age-group adult
insighta profiles list --min-age 25 --max-age 40
insighta profiles list --sort-by age --order desc
insighta profiles list --page 2 --limit 20
insighta profiles get <id>
insighta profiles search "young males from nigeria"
insighta profiles create --name "Harriet Tubman"
insighta profiles export --format csv
```

## Checks

```bash
cargo build
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

