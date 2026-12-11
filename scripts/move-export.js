#!/usr/bin/env node

const fs = require("fs");
const path = require("path");

function removeIfExists(target) {
  if (fs.existsSync(target)) {
    fs.rmSync(target, { recursive: true, force: true });
  }
}

function moveOrCopy(from, to) {
  try {
    fs.renameSync(from, to);
  } catch {
    fs.cpSync(from, to, { recursive: true });
    fs.rmSync(from, { recursive: true, force: true });
  }
}

const appName = process.argv[2];
if (!appName) {
  console.error("Usage: node scripts/move-export.js <web-app-folder-name>");
  process.exit(1);
}

const root = path.resolve(__dirname, "..");
const appDir = path.join(root, "apps", appName);
const outDir = path.join(appDir, "out");
const distDir = path.join(appDir, "dist");

if (!fs.existsSync(appDir)) {
  console.error(`App directory not found: ${appDir}`);
  process.exit(1);
}

if (!fs.existsSync(outDir)) {
  console.error(`Static export folder missing: ${outDir}`);
  process.exit(1);
}

removeIfExists(distDir);
moveOrCopy(outDir, distDir);

console.log(`Static export moved: ${appName}/dist`);
