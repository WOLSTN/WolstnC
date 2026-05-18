# WolstnC - TypeScript Native Compiler

**WolstnC** is a native compiler backend for the [Wolstn](https://github.com/WOLSTN) project. It compiles Wolstn IR (`.wir`) files to native object files (`.o`), which can then be linked into executables.

> **WolstnC is not a standalone compiler.** It requires `.wir` IR files produced by **[WTS](https://github.com/WOLSTN/wts)** (the TypeScript frontend).

## Architecture

```
TypeScript (.ts)
      │
      ▼
   WTS (Frontend) ──────► Wolstn IR (.wir)
                              │
                              ▼
                        WolstnC (Backend)
                              │
                              ▼
                        Object File (.o)
                              │
                              ▼
                          Linker ──────► Executable (.exe)
```

## Prerequisites

- **Go 1.21+** - for building WTS
- **Rust 1.70+** - for building WolstnC
- **Clang/LLVM** or **MSVC** - for linking

## Building from Source

### 1. Clone Repositories

```bash
# Clone WTS (TypeScript frontend)
git clone https://github.com/WOLSTN/wts.git
cd wts

# Clone WolstnC (Native compiler backend)
git clone https://github.com/WOLSTN/wolstnc.git
cd wolstnc
```

### 2. Build WTS

```bash
cd wts
go build -o wts.exe ./cmd/wts
```

### 3. Build WolstnC

```bash
cd wolstnc
cargo build --release
```

The compiled binary will be at `target/release/wolstnc.exe`.

### 4. Build Runtime Libraries

WolstnC requires runtime libraries for linking:

```bash
cd wolstnc

# Build wolstn_std (standard library)
cargo build --release -p wolstn-std

# Build wolstn_rt (runtime)
cargo build --release -p wolstn-rt

# Build wolstn_rt_sys (system runtime)
cargo build --release -p wolstn-rt-sys
```

The compiled libraries will be in `target/release/`:
- `wolstn_std.lib` - Standard library
- `wolstn_rt.lib` - Runtime library
- `wolstn_rt_sys.lib` - System runtime library

## Usage

### Step 1: Emit IR from TypeScript

Use WTS to compile TypeScript to Wolstn IR:

```bash
# Set standard library path
export WOLSTN_STD_PATH=/path/to/wolstnc/target/release

# Emit IR
wts emit-ir main.ts -o main.wir
```

#### IR Options

| Flag | Description |
|------|-------------|
| `--prune` | Remove internal noise types |
| `--compact` | Compact JSON output (smaller file size) |
| `--no-source` | Omit source text from output |

### Step 2: Compile IR to Object File

Use WolstnC to compile IR to native object file:

```bash
wolstnc -i main.wir -o main.o
```

#### Compiler Options

| Flag | Description |
|------|-------------|
| `-i, --input` | Input `.wir` file |
| `-o, --output` | Output file path |
| `--target` | Target platform (default: native) |
| `--opt` | Optimization level 0-3 (default: 0) |
| `--main-no-wtl` | Use `main` as entry point, ignore top-level code |
| `--verbose` | Verbose output |
| `--list-targets` | List available targets |

#### Entry Point Modes

| Mode | Entry Point | Top-Level Code |
|------|-------------|----------------|
| Default | `main` → `__wolstn_toplevel` | Executed in source order |
| `--main-no-wtl` | `main` only | Ignored |

The default mode follows TypeScript semantics where top-level statements execute before `main()`. Use `--main-no-wtl` for traditional C-like behavior.

### Step 3: Link to Executable

Link the object file with runtime libraries:

#### Using Clang (Windows)

```bash
clang -o main.exe main.o wolstn_std.lib wolstn_rt.lib \
    -lws2_32 -ladvapi32 -luserenv -lbcrypt -lkernel32 -lntdll
```

#### Using Clang (Linux)

```bash
clang -o main main.o wolstn_std.lib wolstn_rt.lib -lm -lpthread -ldl
```

#### Using Clang (macOS)

```bash
clang -o main main.o wolstn_std.lib wolstn_rt.lib
```

## Complete Example

```bash
# 1. Set up environment
export WOLSTN_STD_PATH=/path/to/wolstnc/target/release

# 2. Create a TypeScript file
cat > hello.ts << 'EOF'
import { console } from 'wolstn';

function main(): void {
    console.log("Hello, World!");
}

main();
EOF

# 3. Emit IR
wts emit-ir hello.ts -o hello.wir

# 4. Compile to object file
wolstnc -i hello.wir -o hello.o

# 5. Link to executable
clang -o hello.exe hello.o wolstn_std.lib wolstn_rt.lib \
    -lws2_32 -ladvapi32 -luserenv -lbcrypt -lkernel32 -lntdll

# 6. Run
./hello.exe
```

## Supported Targets

### Desktop Platforms

| Target | Description |
|--------|-------------|
| `native` | Host machine (default) |
| `x86_64-linux` | Linux x86_64 |
| `x86_64-windows` | Windows x86_64 (MSVC) |
| `x86_64-macos` | macOS x86_64 |
| `aarch64-linux` | Linux ARM64 |
| `aarch64-macos` | macOS ARM64 (Apple Silicon) |
| `riscv64-linux` | Linux RISC-V 64-bit |

### Web

| Target | Description |
|--------|-------------|
| `wasm32` | WebAssembly 32-bit |

### Bare Metal (Embedded)

| Target Pattern | Description |
|----------------|-------------|
| `bare-arm-<name>` | ARM 32-bit bare metal |
| `bare-aarch64-<name>` | ARM 64-bit bare metal |
| `bare-riscv32-<name>` | RISC-V 32-bit bare metal |
| `bare-riscv64-<name>` | RISC-V 64-bit bare metal |
| `bare-x86_64-<name>` | x86_64 bare metal |

## Project Structure

```
wolstnc/
├── crates/
│   ├── wolstn/           # CLI entry point
│   ├── wolstn-codegen/   # Code generation (Cranelift)
│   ├── wolstn-ir/        # IR parsing and models
│   ├── wolstn-core/      # Core utilities
│   ├── wolstn-module/    # Module system
│   ├── wolstn-rt/        # Runtime library
│   ├── wolstn-std/       # Standard library
│   └── wolstn-rt-sys/    # System runtime (C/assembly)
├── rt/
│   └── wolstn-rt-sys/    # Native runtime implementation
└── Cargo.toml
```

## Standard Library

Wolstn provides a minimal standard library with the following modules:

### console

```typescript
import { console } from 'wolstn';

console.log("Hello, World!");
console.error("Error message");
```

### process

```typescript
import { process } from 'wolstn';

process.exit(0);
```

## Development

```bash
# Build all components
cargo build --release

# Build specific crate
cargo build --release -p wolstn-codegen

# Run tests
cargo test

# Build with debug info
cargo build
```

## License

Apache License 2.0 - see [LICENSE](LICENSE) for details.

## Acknowledgments

- [Cranelift](https://github.com/bytecodealliance/wasmtime/tree/main/cranelift) - Code generation backend
- [WTS](https://github.com/WOLSTN/wts) - TypeScript frontend
- Microsoft TypeScript Team for [TypeScript-go](https://github.com/microsoft/TypeScript-go)
