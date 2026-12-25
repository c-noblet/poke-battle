# Poke Battle

One randomly drawn Pokémon battle per day, published as a static site: <https://c-noblet.github.io/poke-battle/>

Unofficial fan project. Pokémon © Nintendo / Game Freak / The Pokémon Company.

See [GLOSSARY.md](GLOSSARY.md) for the vocabulary.

## Run locally

The sprites are not in this repository. Put them in `assets/` (the content of the private `c-noblet/poke-battle-assets` repository), then:

```sh
cargo run --release -- draw    # records today's battle (Europe/Paris) in draws/
cargo run --release -- build   # renders every draw into site/
cargo test                     # tests that need sprites skip without assets/
```

Open `site/index.html`. `draw` accepts a date (`draw 2026-01-31`) and never rewrites an existing draw.

## Embed today's battle

`today.png` always holds the current battle of the day:

```markdown
[![Battle of the day](https://c-noblet.github.io/poke-battle/today.png)](https://c-noblet.github.io/poke-battle/)
```

GitHub proxies and caches README images, so the picture can lag behind a deploy.

## Publishing

The `publish` workflow draws, commits the draw to `master`, builds and deploys to GitHub Pages (source: "GitHub Actions"). It reads the private sprites with the `ASSETS_TOKEN` secret.

To create the token:

1. GitHub → Settings → Developer settings → Personal access tokens → Fine-grained tokens → Generate new token.
2. Resource owner `c-noblet`, repository access "Only select repositories": `poke-battle-assets`.
3. Repository permissions: **Contents: Read-only** (Metadata is added automatically). Nothing else.
4. In `poke-battle`: Settings → Secrets and variables → Actions → New repository secret named `ASSETS_TOKEN`.

Renew it before it expires, otherwise the workflow fails.

## Data

- `data/pokemon.json`: the 493 species with their generation 4 types, fetched once from [PokeAPI](https://pokeapi.co/).
- `data/characters.toml`: each character's roster (a type, or a team).
- `data/generic_classes.txt`: trainer classes. A sprite matching neither table fails the tests.
