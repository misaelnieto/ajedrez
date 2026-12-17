# ajedrez-wasm

Small `wasm-bindgen` wrapper around the `ajedrez` chess engine (pattern 1: portable core + separate WASM bindings crate).

## Prerequisites

```bash
rustup target add wasm32-unknown-unknown
```

Optional (for producing a JS/TS package):

```bash
cargo install wasm-pack
```

## Checks

```bash
# Native core (default features, includes ANSI board coloring)
cargo check -p ajedrez --lib

# Core compiled for wasm (no ANSI/color dependency)
cargo check -p ajedrez --lib --target wasm32-unknown-unknown --no-default-features

# WASM bindings crate
cargo check -p ajedrez-wasm --target wasm32-unknown-unknown
```

## Build with wasm-pack

```bash
wasm-pack build wasm --target web
```

## Exposed JS API (minimal)

- `new Game()` – creates a game from the standard initial position
- `Game.from_fen(fen: string): Game`
- `game.fen(): string`
- `game.ascii(): string` – plain ASCII/Unicode board rendering (no ANSI colors)
- `game.turn(): "white" | "black"`
- `game.make_move(from: string, to: string): string` – e.g. `make_move("e2", "e4")`
- `game.legal_moves(from: string): string[]` – intrinsic moves for the piece; king moves use the engine's constrained king generator

Notes:
- The wrapper is intentionally thin and does not change engine rules.
- `legal_moves` reflects the engine's current move generation APIs; it is not a full legal-move validator for every piece type.
