import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { createServer } from "node:http";
import { chromium, firefox, webkit } from "playwright";

const generated = new URL("../../target/browser/", import.meta.url);
const wasm = await readFile(new URL("firm_browser_tests_bg.wasm", generated));
const module = await WebAssembly.compile(wasm);
for (const entry of WebAssembly.Module.imports(module)) {
  // Only wasm-bindgen's generated browser adapter may supply imports.
  assert.equal(entry.module, "wbg");
}

const assets = new Map([
  ["/", ["text/html", "<!doctype html><title>Firm browser tests</title>"]],
  ["/firm_browser_tests.js", ["text/javascript", await readFile(new URL("firm_browser_tests.js", generated))]],
  ["/firm_browser_tests_bg.wasm", ["application/wasm", wasm]],
]);
const server = createServer((request, response) => {
  const asset = assets.get(request.url);
  if (!asset) {
    response.writeHead(404).end();
    return;
  }
  response.writeHead(200, { "Content-Type": asset[0] }).end(asset[1]);
});
await new Promise((resolve) => server.listen(0, "127.0.0.1", resolve));

try {
  for (const browserType of [chromium, firefox, webkit]) {
    const browser = await browserType.launch({ headless: true });
    try {
      const page = await browser.newPage();
      page.setDefaultTimeout(30_000);
      await page.goto(`http://127.0.0.1:${server.address().port}`);
      const count = await page.evaluate(async () => {
        const { default: initialize } = await import("/firm_browser_tests.js");
        const exports = await initialize();
        return exports.run_workspace_checks();
      });
      assert.equal(count, 3);
      console.log(`${browserType.name()}: ${count} workspace checks passed`);
    } finally {
      await browser.close();
    }
  }
} finally {
  await new Promise((resolve) => server.close(resolve));
}
