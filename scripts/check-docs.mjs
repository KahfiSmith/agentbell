#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";

const repoRoot = path.resolve(import.meta.dirname, "..");

const requiredFiles = [
  "README.md",
  "AGENTS.md",
  "CHANGELOG.md",
  "docs/README.md",
  "docs/architecture.md",
  "docs/protocol.md",
  "docs/adapters.md",
  "docs/security.md",
  "docs/conventions.md",
  "docs/adr/README.md",
  "docs/specs/_template/01-spec.md",
  "docs/specs/_template/02-clarify.md",
  "docs/specs/_template/03-plan.md",
  "docs/specs/_template/04-tasks.md",
  "docs/specs/_template/05-evidence.md",
];

let failures = 0;

for (const rel of requiredFiles) {
  const abs = path.join(repoRoot, rel);
  if (!fs.existsSync(abs)) {
    console.error(`[docs:check] Missing required doc: ${rel}`);
    failures++;
  }
}

function walkMarkdown(dir) {
  const results = [];
  if (!fs.existsSync(dir)) return results;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    if (entry.name === "node_modules" || entry.name === "target" || entry.name === ".git") {
      continue;
    }
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      results.push(...walkMarkdown(full));
    } else if (entry.isFile() && entry.name.endsWith(".md")) {
      results.push(full);
    }
  }
  return results;
}

const mdFiles = [
  path.join(repoRoot, "README.md"),
  path.join(repoRoot, "AGENTS.md"),
  ...walkMarkdown(path.join(repoRoot, "docs")),
];

const linkRegex = /\[[^\]]+\]\(([^)]+)\)/g;

for (const file of mdFiles) {
  if (!fs.existsSync(file)) continue;
  const content = fs.readFileSync(file, "utf8");
  for (const match of content.matchAll(linkRegex)) {
    const rawTarget = match[1].trim();
    if (
      rawTarget.startsWith("http://") ||
      rawTarget.startsWith("https://") ||
      rawTarget.startsWith("mailto:") ||
      rawTarget.startsWith("#")
    ) {
      continue;
    }
    const targetPath = rawTarget.split("#")[0];
    if (!targetPath) continue;
    const resolved = path.resolve(path.dirname(file), targetPath);
    if (!fs.existsSync(resolved)) {
      const relFile = path.relative(repoRoot, file);
      console.error(`[docs:check] Broken link in ${relFile}: (${rawTarget})`);
      failures++;
    }
  }
}

if (failures > 0) {
  console.error(`[docs:check] Failed with ${failures} issue(s).`);
  process.exit(1);
}

console.log(`[docs:check] OK — validated ${mdFiles.length} markdown files.`);
