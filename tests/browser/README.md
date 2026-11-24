# Browser workspace tests

Build and query a workspace from source strings on `wasm32-unknown-unknown`.
The same fixtures run as native Rust tests and in Chromium, Firefox, and WebKit.

These checks cover parsing, Unicode strings, schema validation, entity queries,
cross-source relationships, missing schemas, and malformed source. They do not
exercise filesystem loaders or establish that the CLI, LSP, and MCP run in browsers.

## Requirements

- Rust with `rustup target add wasm32-unknown-unknown`.
- Clang with a WebAssembly backend and LLVM's archiver. Apple Clang does not
  provide this backend; on macOS install LLVM with `brew install llvm`.
- Node.js 22 or newer.
- `wasm-bindgen-cli` matching the `wasm-bindgen` version in the root `Cargo.lock`:
  `cargo install wasm-bindgen-cli --version 0.2.104 --locked`.

Tree-sitter 0.27 and tree-sitter-language 0.1.9 supply the C headers/runtime
needed by the parser. No Emscripten SDK, WASI runtime, or filesystem shim is used.
The generated wasm-bindgen adapter supplies browser date/time support used by
Chrono. The test runner rejects imports outside that adapter.

## Run

From the repository root, configure the compiler on macOS:

```sh
export CC_wasm32_unknown_unknown="$(brew --prefix llvm)/bin/clang"
export AR_wasm32_unknown_unknown="$(brew --prefix llvm)/bin/llvm-ar"
```

On Linux, use a WebAssembly-capable `clang` and `llvm-ar` on `PATH`.
Then run:

```sh
cargo test -p firm-browser-tests
cargo build --locked -p firm-browser-tests --target wasm32-unknown-unknown
wasm-bindgen --target web --out-dir target/browser \
  target/wasm32-unknown-unknown/debug/firm_browser_tests.wasm
cd tests/browser
npm ci
npx playwright install --with-deps chromium firefox webkit
npm test
```

The browser runner serves only generated test artifacts over a loopback HTTP
server. Knowledge records are supplied as strings inside the test module;
no knowledge files are fetched or exposed to the browser. All browser processes
and the test server are closed after the run.

## Library use

Use `firm_lang::parser::dsl::parse_source(content, Some(logical_path))` and
`Workspace::add_parsed_source` to assemble a workspace in memory, then call
`Workspace::build`. Use `firm_core::graph::EntityGraph` for queries and relationships.

`Workspace::load_file` and `Workspace::load_directory` remain native convenience
APIs. This change does not add browser filesystem access or enforce an
application's source-authorization/path policy.
