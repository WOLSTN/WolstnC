# wolstnc

Wolstn native compiler — TypeScript to native code.

## Architecture

```
wts (Go) → .wir (JSON IR) → wolstnc (Rust) → .o / native binary
```

## Crates

| Crate | Purpose |
|-------|---------|
| `wolstn-ir` | IR types (serde), aligned with wts output |
| `wolstn-codegen` | Cranelift codegen: IR → .o |
| `wolstn-rt` | Runtime: GC, allocator |
| `wolstn-core` | Core types (no alloc, no OS) |
| `wolstn-std` | Standard library (Array, Promise, etc.) |
| `wolstn` | CLI binary (`wolstnc`) |

## Usage

```bash
# Build
cargo build --release

# Compile .wir to object file
./target/release/wolstnc -i input.wir -o output.o
```

## Dependencies

- **wts**: Go-based TS frontend, emits `.wir` files
- **Cranelift**: Code generation backend
