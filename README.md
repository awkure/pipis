# Pipis

A reactive Rust framework for building web apps with WebAssembly.

## Build

```bash
npm run build
```

## Examples

### Counter

```bash
npm run counter
```

Opens at http://localhost:8080

### Routing

Multi-page app with hash-based routing:

```bash
npm run routing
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
│   ├── counter/      # Counter example
│   └── routing/      # Multi-page routing example
└── pkg/              # Built wasm output
```

