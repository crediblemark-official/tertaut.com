import { existsSync, readdirSync, readFileSync, statSync } from "fs";
import { join, relative } from "path";

const ROOT = process.cwd();
const MANIFEST_PATH = join(ROOT, "docs/ui-manifest.json");
const WEB_SRC = join(ROOT, "web/src");

function walk(dir: string): string[] {
  const out: string[] = [];
  for (const entry of readdirSync(dir)) {
    const full = join(dir, entry);
    if (statSync(full).isDirectory()) {
      out.push(...walk(full));
    } else if (/\.(vue|astro|ts|css)$/.test(entry)) {
      out.push(full);
    }
  }
  return out;
}

const errors: string[] = [];

if (!existsSync(MANIFEST_PATH)) {
  errors.push("Missing docs/ui-manifest.json");
} else {
  const manifest = JSON.parse(readFileSync(MANIFEST_PATH, "utf-8"));
  for (const field of [
    "version",
    "updatedAt",
    "design",
    "components",
    "patterns",
    "pages",
    "decisions",
    "deprecated",
  ]) {
    if (!(field in manifest)) {
      errors.push(`docs/ui-manifest.json missing required field: ${field}`);
    }
  }
  for (const item of [...(manifest.components ?? []), ...(manifest.pages ?? [])]) {
    if (!item.file || !existsSync(join(ROOT, item.file))) {
      errors.push(`Manifest entry file not found: ${item.file ?? item.name}`);
    }
  }
}

const files = walk(WEB_SRC);
const hexInClassRe = /class="[^"]*#[0-9a-fA-F]{3,8}/;
const brutalRe = /\bbrutal-[a-z0-9-]+/;
const violetRe = /\b(?:bg|text|border|ring)-violet-[0-9]+/;

for (const file of files) {
  const rel = relative(ROOT, file);
  const content = readFileSync(file, "utf-8");
  const lines = content.trimEnd().split("\n");

  if (file.endsWith(".vue")) {
    const isView = rel.includes("/views/");
    const max = isView ? 300 : 250;
    if (lines.length > max) {
      errors.push(`Line budget exceeded (${lines.length}/${max}): ${rel}`);
    }
  }

  lines.forEach((line, idx) => {
    const ln = idx + 1;
    if (hexInClassRe.test(line)) {
      errors.push(`Hex color in class attribute at ${rel}:${ln}`);
    }
    if (brutalRe.test(line)) {
      errors.push(`Deprecated .brutal-* class at ${rel}:${ln}`);
    }
    if (violetRe.test(line)) {
      errors.push(`Forbidden violet utility (SIG-01) at ${rel}:${ln}`);
    }
  });
}

if (errors.length > 0) {
  console.error(`ui:check failed with ${errors.length} issue(s):`);
  for (const err of errors) console.error(`  - ${err}`);
  process.exit(1);
}

console.log(`ui:check passed (${files.length} files verified against SIG-01 & manifest).`);
