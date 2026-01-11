# Pipis

A reactive Rust framework for building web apps with WebAssembly.

## Build

```bash
npm run build
```

## Run Counter Example

```bash
npm run counter
```

Opens at http://localhost:8080

## Project Structure

```
pipis/
├── src/              # Core library
│   ├── lib.rs        # Exports
│   ├── dom.rs        # DOM builders
│   ├── effects.rs    # Reactive primitives
│   └── router.rs     # Hash router
├── examples/
│   └── counter/      # Counter example
│       ├── src/
│       │   ├── lib.rs
│       │   └── main.rs
│       └── static/
│           └── index.html
└── pkg/              # Built wasm output
```

