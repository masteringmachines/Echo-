# Echo

A personal Markov chain voice generator, written in Rust. Feed it your own journal entries, texts, or tweet exports, and it generates short fragments in a voice trained entirely on your own writing — not Shakespeare, not a scraped corpus, just you.

Output is framed as recovered archive fragments rather than raw generator output: sepia-toned text, an optional typewriter animation, and a mood system that lets the same underlying engine speak in different registers depending on which slice of your writing it's sampling from.

```
[fragment #0182 — late-night — recovered]
I keep circling the same idea, turning it over, until it stops meaning anything.
```

## How it works

Echo builds two Markov chains from your text at once — a bigram model (1-word context) and a trigram model (2-word context) — and generates sentences by trying the trigram first, falling back to the bigram whenever the trigram has no match. This backoff is what keeps generation from dead-ending on a small, personal-scale corpus, where a pure trigram model runs out of coverage constantly.

Sentences are additionally partitioned by **mood**. Tag an entry with a `#late-night`, `#work`, `#reflective`, or any custom `#tag` line, and Echo builds that mood's chain from only those sentences — so `echo --mood=late-night` sounds different from `echo --mood=work`, even though it's the same engine. Untagged entries get a lightweight heuristic mood (based on punctuation density and sentence length) so the feature still works on completely untagged text.

See [`docs/design.md`](docs/design.md) if you want the full reasoning behind each design decision (why the chain is `HashMap<Vec<String>, Vec<String>>`, why moods are separate chains instead of a filter, etc.) — it's written as a teaching walkthrough, not just a spec.

## Getting started

Requires the Rust toolchain ([rustup.rs](https://rustup.rs)).

```bash
git clone <this-repo>
cd echo
cargo run -- --input data/sample.txt
```

Try it with a specific mood:

```bash
cargo run -- --mood=late-night -n 5
```

Disable the typewriter effect for scripting/piping:

```bash
cargo run -- --no-typewriter
```

Save generated fragments to a running log:

```bash
cargo run -- --save
```

## Using your own writing

Point `--input` at any plaintext file. Entries are separated by **blank lines**; an entry can optionally start with a `#tag` line to set its mood explicitly:

```
#late-night
Text of the entry goes here, can span multiple sentences.

#work
Another entry, different mood.

Untagged entries work too — mood gets inferred automatically.
```

This works well with exported journals, Notes.app exports, or a text dump of your own tweets/texts (one entry per block).

**Privacy note:** name your personal source file with a `.private.txt` suffix (e.g. `data/journal.private.txt`) and it's automatically excluded from git via `.gitignore`. Only `data/sample.txt` — placeholder text, not anyone's real writing — is tracked in this repo.

## CLI options

| Flag | Description |
|---|---|
| `-i, --input <path>` | Source text file (default: `data/sample.txt`) |
| `-m, --mood <mood>` | Filter to a mood (`late-night`, `work`, `reflective`, `wired`, or any custom tag you used) |
| `-n, --count <n>` | Number of fragments to generate (default: 3) |
| `--no-typewriter` | Print instantly instead of animating |
| `--save` | Append generated fragments to `fragments.log` |

## Project structure

```
echo/
├── Cargo.toml
├── data/
│   └── sample.txt        # placeholder training text (safe to commit)
├── docs/
│   └── design.md         # the "why" behind every design decision
└── src/
    ├── main.rs            # CLI wiring and orchestration
    ├── ingest.rs           # file I/O: loading entries
    ├── tokenize.rs         # pure logic: sentence/word splitting
    ├── chain.rs            # the Markov model itself
    ├── mood.rs             # mood tagging and heuristic classification
    ├── generate.rs         # backoff-based sentence generation
    └── display.rs          # sepia/typewriter terminal rendering
```

`tokenize.rs` and `chain.rs` contain no I/O and are unit tested directly (`cargo test`) — the impure edges (`ingest.rs`, `display.rs`) stay thin on purpose.

## Running tests

```bash
cargo test
```

## Roadmap ideas

- `--blend=you,friend` — merge two people's chains into one voice
- Export a fragment as a shareable styled image
- `--drift` mode that increases randomness over a session

## License

MIT — see [LICENSE](LICENSE).
