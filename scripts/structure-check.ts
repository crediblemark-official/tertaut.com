#!/usr/bin/env bun
/**
 * Structure & Modularity Checker.
 *
 * Menegakkan hukum codebase: file tidak menumpuk, dependensi satu arah,
 * tanpa barrel, tanpa siklus, tanpa util "gudang sampah".
 *
 *   bun run structure:check
 *   bun run structure:check --json
 *   bun run structure:check --strict   # warning ikut menggagalkan
 *   bun run structure:check --config path/to/structure.config.json
 *
 * Exit 1 jika ada pelanggaran keras.
 */
import fs from "node:fs";
import path from "node:path";

interface LineBudget {
  glob: string;
  max: number;
  label?: string;
}

interface LayerRule {
  from: string;
  to: string;
  message?: string;
}

interface Config {
  include?: string[];
  lineBudgets?: LineBudget[];
  defaultBudget?: number;
  exempt?: string[];
  forbidBarrelFiles?: boolean;
  maxExportsPerFile?: number;
  junkDrawerMaxExports?: number;
  moduleRoot?: string;
  modulePublicFiles?: string[];
  forbidCrossLayer?: LayerRule[];
  aliases?: Record<string, string>;
}

const args = process.argv.slice(2);
const has = (name: string): boolean => args.includes(name);
const valueAfter = (name: string): string | undefined => {
  const index = args.indexOf(name);
  return index >= 0 ? args[index + 1] : undefined;
};

if (has("--help") || has("-h")) {
  console.log(`Structure & Modularity Checker

  --config <path>   default: structure.config.json
  --json            output mesin
  --strict          warning ikut dianggap error
`);
  process.exit(0);
}

const configPath = valueAfter("--config") ?? "structure.config.json";
const jsonMode = has("--json");
const strict = has("--strict");

const errors: string[] = [];
const warnings: string[] = [];

function fail(message: string): void {
  errors.push(message);
}

function warn(message: string): void {
  warnings.push(message);
}

let config: Config = {};
if (fs.existsSync(configPath)) {
  try {
    config = JSON.parse(fs.readFileSync(configPath, "utf-8")) as Config;
  } catch (error) {
    console.error(
      `❌ Config bukan JSON valid: ${error instanceof Error ? error.message : String(error)}`
    );
    process.exit(1);
  }
} else {
  warn(`Config ${configPath} tidak ada; memakai default longgar.`);
}

const include = config.include ?? ["src"];
const lineBudgets = config.lineBudgets ?? [];
const exempt = config.exempt ?? [];
const aliases = config.aliases ?? {};
const maxExports = config.maxExportsPerFile ?? 15;
const junkMax = config.junkDrawerMaxExports ?? 8;
const moduleRoot = config.moduleRoot;
const modulePublic = new Set(config.modulePublicFiles ?? []);

const SKIP_DIRS = new Set([
  "node_modules",
  ".git",
  "dist",
  "build",
  "coverage",
  ".next",
  ".output",
  ".nuxt",
  ".svelte-kit",
  "vendor",
]);
const CODE_EXT = new Set([".ts", ".tsx", ".js", ".jsx", ".mjs", ".vue"]);

function expandBraces(pattern: string): string[] {
  const start = pattern.indexOf("{");
  if (start < 0) return [pattern];
  const end = pattern.indexOf("}", start);
  if (end < 0) return [pattern];
  const before = pattern.slice(0, start);
  const after = pattern.slice(end + 1);
  const options = pattern.slice(start + 1, end).split(",");
  return options.flatMap((option) => expandBraces(`${before}${option}${after}`));
}

function globToRegex(glob: string): RegExp {
  let source = "";
  for (let i = 0; i < glob.length; i++) {
    const char = glob[i];
    if (char === "*") {
      if (glob[i + 1] === "*") {
        if (glob[i + 2] === "/") {
          source += "(?:.*/)?";
          i += 2;
        } else {
          source += ".*";
          i += 1;
        }
      } else {
        source += "[^/]*";
      }
    } else if (char === "?") {
      source += "[^/]";
    } else if ("\\^$+.[]()|{}".includes(char)) {
      source += `\\${char}`;
    } else {
      source += char;
    }
  }
  return new RegExp(`^${source}$`);
}

const regexCache = new Map<string, RegExp[]>();

function matches(file: string, glob: string): boolean {
  let patterns = regexCache.get(glob);
  if (!patterns) {
    patterns = expandBraces(glob).map(globToRegex);
    regexCache.set(glob, patterns);
  }
  return patterns.some((pattern) => pattern.test(file));
}

function collectFiles(dir: string, acc: string[]): void {
  if (!fs.existsSync(dir)) return;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name.startsWith(".") && entry.name !== ".github") continue;
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (!SKIP_DIRS.has(entry.name)) collectFiles(full, acc);
      continue;
    }
    if (CODE_EXT.has(path.extname(entry.name))) acc.push(full);
  }
}

function toPosix(file: string): string {
  return path.relative(process.cwd(), file).split(path.sep).join("/");
}

const files: string[] = [];
for (const dir of include) collectFiles(dir, files);
const unique = [...new Set(files.map((file) => path.resolve(file)))];
const relative = unique.map(toPosix);
const contents = new Map<string, string>();
for (let i = 0; i < unique.length; i++)
  contents.set(relative[i], fs.readFileSync(unique[i], "utf-8"));

const isExempt = (file: string): boolean => exempt.some((glob) => matches(file, glob));

// ---------------------------------------------------------------- budgets
let totalLines = 0;
const sizes: Array<{ file: string; lines: number }> = [];
for (const [file, text] of contents) {
  const lines = text.replace(/\s+$/, "").split(/\r?\n/).length;
  totalLines += lines;
  sizes.push({ file, lines });
  if (isExempt(file)) continue;
  const budget = lineBudgets.find((item) => matches(file, item.glob));
  const limit = budget?.max ?? config.defaultBudget;
  if (limit === undefined) continue;
  if (lines > limit) {
    const label = budget?.label ?? "file";
    fail(`${file}: ${lines} baris > batas ${limit} (${label}). Pecah sekarang, jangan menunda.`);
  }
}
sizes.sort((a, b) => b.lines - a.lines);

// ---------------------------------------------------------------- imports
interface ImportRef {
  spec: string;
}

function extractImports(text: string): ImportRef[] {
  const refs: ImportRef[] = [];
  const patterns = [
    /(?:import|export)[^'"\n]*?\bfrom\s*['"]([^'"]+)['"]/g,
    /import\s*['"]([^'"]+)['"]/g,
    /import\(\s*['"]([^'"]+)['"]\s*\)/g,
  ];
  for (const pattern of patterns) {
    for (const match of text.matchAll(pattern)) refs.push({ spec: match[1] });
  }
  return refs;
}

const resolvable = new Set(relative);

function resolveSpecifier(fromFile: string, spec: string): string | null {
  let base: string | null = null;
  if (spec.startsWith(".")) {
    base = path.resolve(path.dirname(path.resolve(fromFile)), spec);
  } else {
    for (const [alias, target] of Object.entries(aliases)) {
      if (spec === alias || spec.startsWith(`${alias}/`)) {
        const rest = spec === alias ? "" : spec.slice(alias.length + 1);
        base = path.resolve(target, rest);
        break;
      }
    }
  }
  if (!base) return null;

  const candidates = [
    base,
    `${base}.ts`,
    `${base}.tsx`,
    `${base}.js`,
    `${base}.jsx`,
    `${base}.vue`,
    `${base}.mjs`,
    base.replace(/\.js$/, ".ts"),
    path.join(base, "index.ts"),
    path.join(base, "index.js"),
  ];
  for (const candidate of candidates) {
    const rel = toPosix(candidate);
    if (resolvable.has(rel)) return rel;
  }
  return null;
}

const graph = new Map<string, Set<string>>();
for (const [file, text] of contents) {
  const targets = new Set<string>();
  for (const ref of extractImports(text)) {
    const resolved = resolveSpecifier(file, ref.spec);
    if (resolved && resolved !== file) targets.add(resolved);
  }
  graph.set(file, targets);
}

// ---------------------------------------------------------------- barrels
if (config.forbidBarrelFiles !== false) {
  for (const [file, text] of contents) {
    const base = path.basename(file);
    if (base !== "index.ts" && base !== "index.js") continue;
    const meaningful = text
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter(
        (line) =>
          line !== "" &&
          !line.startsWith("//") &&
          !line.startsWith("/*") &&
          !line.startsWith("*") &&
          !line.endsWith("*/")
      );
    if (meaningful.length === 0) continue;
    const onlyReexports = meaningful.every((line) =>
      /^export\s+(?:\*|\{[^}]*\})\s+from\s+['"]/.test(line)
    );
    if (onlyReexports) fail(`${file}: barrel file (re-export). Impor langsung ke sumbernya.`);
  }
}

// ---------------------------------------------------------------- cycles
const state = new Map<string, "visiting" | "done">();
const stack: string[] = [];
const seenCycles = new Set<string>();

function walkCycles(node: string): void {
  state.set(node, "visiting");
  stack.push(node);
  for (const next of graph.get(node) ?? []) {
    const status = state.get(next);
    if (status === "visiting") {
      const start = stack.indexOf(next);
      const cycle = [...stack.slice(start), next];
      const key = [...cycle].sort().join("|");
      if (!seenCycles.has(key)) {
        seenCycles.add(key);
        fail(`Circular dependency: ${cycle.join(" -> ")}`);
      }
    } else if (!status) {
      walkCycles(next);
    }
  }
  stack.pop();
  state.set(node, "done");
}

for (const file of relative) if (!state.get(file)) walkCycles(file);

// ---------------------------------------------------------------- layers
for (const rule of config.forbidCrossLayer ?? []) {
  for (const [file, targets] of graph) {
    if (!matches(file, rule.from)) continue;
    for (const target of targets) {
      if (!matches(target, rule.to)) continue;
      fail(`${file}: ${rule.message ?? `dilarang mengimpor ${target}`} (${target})`);
    }
  }
}

// ---------------------------------------------------------------- module isolation
if (moduleRoot) {
  for (const [file, targets] of graph) {
    const fromPrefix = `${moduleRoot}/`;
    if (!file.startsWith(fromPrefix)) continue;
    const fromModule = file.slice(fromPrefix.length).split("/")[0];
    for (const target of targets) {
      if (!target.startsWith(fromPrefix)) continue;
      const rest = target.slice(fromPrefix.length);
      const toModule = rest.split("/")[0];
      if (toModule === fromModule) continue;
      const inner = rest.slice(toModule.length + 1);
      if (modulePublic.has(inner) || modulePublic.has(path.basename(inner))) continue;
      fail(
        `${file}: deep import ke internal modul "${toModule}" (${inner}). Gunakan file publik: ${[...modulePublic].join(", ")}.`
      );
    }
  }
}

// ---------------------------------------------------------------- exports
const exportedNames = new Map<string, Set<string>>();
const allowDuplicate = new Set([
  "schema",
  "handler",
  "config",
  "router",
  "routes",
  "metadata",
  "props",
  "emits",
  "default",
  "types",
  "options",
]);

for (const [file, text] of contents) {
  if (isExempt(file)) continue;
  const declarations = [
    ...text.matchAll(
      /^\s*export\s+(?:default\s+)?(?:async\s+)?(function|class|const|let|var|interface|type|enum)\s+([A-Za-z0-9_]+)/gm
    ),
  ];
  if (declarations.length > maxExports) {
    warn(`${file}: ${declarations.length} export > ${maxExports}. Pecah per peran/domain.`);
  }
  const base = path.basename(file).replace(/\.[^.]+$/, "");
  if (["utils", "helpers", "misc"].includes(base) && declarations.length > junkMax) {
    warn(
      `${file}: util "gudang sampah" (${declarations.length} export). Pecah per domain (currency, date, string, ...).`
    );
  }
  for (const match of declarations) {
    const kind = match[1];
    const name = match[2];
    if (!["function", "class", "const"].includes(kind)) continue;
    if (!exportedNames.has(name)) exportedNames.set(name, new Set());
    exportedNames.get(name)?.add(file);
  }
}

for (const [name, owners] of exportedNames) {
  if (owners.size < 2 || allowDuplicate.has(name) || name.length <= 3) continue;
  warn(
    `"${name}" didefinisikan di ${owners.size} file (${[...owners].join(", ")}). Kandidat duplikasi — terapkan DRY.`
  );
}

// ---------------------------------------------------------------- report
const summary = {
  files: relative.length,
  totalLines,
  largest: sizes.slice(0, 5),
  errors: errors.length,
  warnings: warnings.length,
};

if (jsonMode) {
  console.log(JSON.stringify({ ok: errors.length === 0, ...summary, errors, warnings }, null, 2));
} else {
  console.log("🧱 Structure & Modularity Check\n");
  console.log(`File     : ${summary.files}`);
  console.log(`Total    : ${summary.totalLines} baris`);
  console.log("Terbesar :");
  for (const item of summary.largest) console.log(`  - ${item.file} (${item.lines})`);

  if (warnings.length > 0) {
    console.log("\n⚠️  Peringatan:");
    for (const warning of warnings.slice(0, 40)) console.log(`  ! ${warning}`);
    if (warnings.length > 40) console.log(`  ! ...dan ${warnings.length - 40} lainnya.`);
  }
  if (errors.length > 0) {
    console.log("\n❌ Error:");
    for (const error of errors.slice(0, 60)) console.log(`  ✗ ${error}`);
    if (errors.length > 60) console.log(`  ✗ ...dan ${errors.length - 60} lainnya.`);
    console.log(
      "\nPecah file, arahkan impor satu arah, dan hapus barrel. Jangan menunda refactor."
    );
  } else {
    console.log("\n✅ Struktur modular & dependensi satu arah.");
  }
}

process.exit(errors.length > 0 || (strict && warnings.length > 0) ? 1 : 0);
