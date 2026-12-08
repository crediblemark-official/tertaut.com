import { existsSync, readFileSync } from "fs";
import { join } from "path";

const ROOT = process.cwd();
const MANIFEST_PATH = join(ROOT, "config/env.manifest.json");

interface EnvVarSpec {
  name: string;
  requiredInProduction?: boolean;
  secret?: boolean;
  default?: string;
}

function parseEnvFile(filePath: string): Map<string, string> {
  const map = new Map<string, string>();
  const raw = readFileSync(filePath, "utf-8");
  for (const line of raw.split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#")) continue;
    const eq = trimmed.indexOf("=");
    if (eq <= 0) continue;
    const key = trimmed.slice(0, eq).trim();
    const val = trimmed.slice(eq + 1).trim();
    map.set(key, val);
  }
  return map;
}

if (!existsSync(MANIFEST_PATH)) {
  console.error("Missing config/env.manifest.json");
  process.exit(1);
}

const manifest = JSON.parse(readFileSync(MANIFEST_PATH, "utf-8")) as {
  variables: EnvVarSpec[];
};
const manifestKeys = new Set(manifest.variables.map((v) => v.name));
const errors: string[] = [];

const examplePath = join(ROOT, ".env.example");
if (!existsSync(examplePath)) {
  errors.push("Missing .env.example");
} else {
  const exampleVars = parseEnvFile(examplePath);
  for (const spec of manifest.variables) {
    if (!exampleVars.has(spec.name)) {
      errors.push(`.env.example missing manifest key: ${spec.name}`);
    } else if (spec.secret) {
      const val = exampleVars.get(spec.name) ?? "";
      const isPlaceholder =
        val === "" ||
        val.includes("change-this") ||
        val.includes("localhost") ||
        val.startsWith("<");
      if (!isPlaceholder) {
        errors.push(`.env.example leaks non-placeholder secret value for ${spec.name}`);
      }
    }
  }
  for (const key of exampleVars.keys()) {
    if (!manifestKeys.has(key)) {
      errors.push(`.env.example contains orphan key not in manifest: ${key}`);
    }
  }
}

for (const envName of [".env", ".env.production"]) {
  const envPath = join(ROOT, envName);
  if (!existsSync(envPath)) continue;
  const envVars = parseEnvFile(envPath);
  for (const key of envVars.keys()) {
    if (!manifestKeys.has(key)) {
      errors.push(`${envName} contains orphan key not in manifest: ${key}`);
    }
  }
  for (const spec of manifest.variables) {
    if (!envVars.has(spec.name)) {
      errors.push(`${envName} missing manifest key: ${spec.name}`);
    }
  }
}

if (errors.length > 0) {
  console.error(`env:check failed with ${errors.length} issue(s):`);
  for (const err of errors) console.error(`  - ${err}`);
  process.exit(1);
}

console.log(`env:check passed (${manifest.variables.length} manifest keys verified).`);
