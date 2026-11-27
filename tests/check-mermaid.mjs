/**
 * Check that every mermaid diagram in the vault parses.
 *
 * Uses mermaid's own parser inside jsdom, so it needs no browser and runs in
 * about a second. A diagram that does not parse is a diagram nobody can
 * read, so it fails the build.
 */
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { JSDOM } from "jsdom";

const ROOT = fileURLToPath(new URL("..", import.meta.url));

const SKIP = new Set([".git", ".obsidian", ".prowl", "node_modules"]);

function markdownFiles(dir) {
  const out = [];
  for (const entry of readdirSync(dir)) {
    if (SKIP.has(entry)) continue;
    const full = join(dir, entry);
    if (statSync(full).isDirectory()) {
      out.push(...markdownFiles(full));
    } else if (entry.endsWith(".md")) {
      out.push(full);
    }
  }
  return out;
}

function diagrams(text) {
  const out = [];
  const re = /```mermaid\n([\s\S]*?)```/g;
  let m;
  while ((m = re.exec(text)) !== null) {
    out.push({
      source: m[1],
      line: text.slice(0, m.index).split("\n").length,
    });
  }
  return out;
}

// Give mermaid a real DOM to work against.
const dom = new JSDOM("<!doctype html><html><body></body></html>", {
  pretendToBeVisual: true,
});
globalThis.window = dom.window;
globalThis.document = dom.window.document;
// Node defines navigator as a getter-only property, so it must be replaced
// rather than assigned.
Object.defineProperty(globalThis, "navigator", {
  value: dom.window.navigator,
  configurable: true,
  writable: true,
});
globalThis.Element = dom.window.Element;
globalThis.HTMLElement = dom.window.HTMLElement;
globalThis.SVGElement = dom.window.SVGElement;
globalThis.Node = dom.window.Node;
globalThis.DOMParser = dom.window.DOMParser;
globalThis.XMLSerializer = dom.window.XMLSerializer;
globalThis.getComputedStyle = dom.window.getComputedStyle;
globalThis.requestAnimationFrame = dom.window.requestAnimationFrame;
globalThis.MutationObserver = dom.window.MutationObserver;

const { default: mermaid } = await import("mermaid");
mermaid.initialize({ startOnLoad: false, securityLevel: "loose" });

const files = markdownFiles(ROOT);
let total = 0;
const failures = [];

for (const file of files) {
  const text = readFileSync(file, "utf8");
  for (const d of diagrams(text)) {
    total++;
    try {
      await mermaid.parse(d.source);
    } catch (err) {
      failures.push({
        file: relative(ROOT, file),
        line: d.line,
        message: String(err?.message ?? err),
      });
    }
  }
}

console.log(`checked ${total} mermaid diagram(s) across ${files.length} files`);

if (failures.length > 0) {
  console.error(`\n${failures.length} diagram(s) failed to parse:\n`);
  for (const f of failures) {
    console.error(`  ${f.file}:${f.line}`);
    console.error(
      `    ${f.message.split("\n").slice(0, 6).join("\n    ")}\n`,
    );
  }
  process.exit(1);
}

console.log("all diagrams parse");
