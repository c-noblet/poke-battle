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

## Checks

GitHub Actions compiles and tests nothing. A versioned `pre-push` hook runs `scripts/check.sh` (fmt, clippy, tests, cargo-deny) on the working tree. Enable it once per clone; it needs `assets/` and [cargo-deny](https://github.com/EmbarkStudios/cargo-deny):

```sh
git config core.hooksPath .githooks
```

## Release

The site is produced by the binary of the latest GitHub Release, so a change to the code or to `data/` goes live only once released. The AI agent handles releases (see [AGENTS.md](AGENTS.md)): after pushing such a change to `main`, it runs the script below and checks the `publish` run. Nobody releases by hand. Each release carries `THIRD-PARTY-NOTICES.txt` (from `scripts/notices.sh`) and the Rust standard library notices.

```sh
scripts/release.sh               # checks, builds a static binary, releases it, runs publish
scripts/release.sh --no-publish  # same without running publish
```

Open `site/index.html`. `draw` accepts a date (`draw 2026-01-31`) and never rewrites an existing draw.

## Embed today's battle

`today.png` always holds the current battle of the day:

```markdown
[![Battle of the day](https://c-noblet.github.io/poke-battle/today.png)](https://c-noblet.github.io/poke-battle/)
```

[![Battle of the day](https://c-noblet.github.io/poke-battle/today.png)](https://c-noblet.github.io/poke-battle/)


GitHub proxies and caches README images, so the picture can lag behind a deploy.

## Publishing

The `publish` workflow runs daily: it downloads the released binary, checks its sha256, draws, commits the draw to `main`, builds and deploys to GitHub Pages (source: "GitHub Actions"). It reads the private sprites with the `ASSETS_TOKEN` secret.

To create the token:

1. GitHub → Settings → Developer settings → Personal access tokens → Fine-grained tokens → Generate new token.
2. Resource owner `c-noblet`, repository access "Only select repositories": `poke-battle-assets`.
3. Repository permissions: **Contents: Read-only** (Metadata is added automatically). Nothing else.
4. In `poke-battle`: Settings → Secrets and variables → Actions → New repository secret named `ASSETS_TOKEN`.

Renew it before it expires, otherwise the workflow fails.

## Data

- `data/pokemon.json`: the 493 species with their generation 4 types, fetched once from [PokeAPI](https://pokeapi.co/).
- `data/characters.toml`: each character's roster (a type, the species of their in-game parties, or any).
- `data/generic_classes.txt`: trainer classes. A sprite matching neither table fails the tests.

## Credits and licences

The code is under the [MIT licence](LICENSE). It does not cover the sprites, the font, or the Pokémon names and data.

- Font: [Pokemon Pixel Font](https://fontstruct.com/fontstructions/show/299827) by SpyroSteak (FontStruct), [CC BY-SA 3.0](https://creativecommons.org/licenses/by-sa/3.0/), rasterized and recolored.
- `data/pokemon.json` comes from PokeAPI, under the BSD 3-Clause licence:

```text
Copyright (c) © 2013–2023 Paul Hallett and PokéAPI contributors 
(https://github.com/PokeAPI/pokeapi#contributing). Pokémon and Pokémon 
character names are trademarks of Nintendo.

All rights reserved.

Redistribution and use in source and binary forms, with or without 
modification, are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this 
list of conditions and the following disclaimer.

* Redistributions in binary form must reproduce the above copyright notice, 
this list of conditions and the following disclaimer in the documentation 
and/or other materials provided with the distribution.

* Neither the name of PokéAPI nor the names of its contributors may be used to 
endorse or promote products derived from this software without specific prior 
written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND 
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED 
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE 
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE LIABLE 
FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL 
DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR 
SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER 
CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, 
OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE 
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.

```
