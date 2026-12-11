#!/usr/bin/env node

const fs = require("fs");
const path = require("path");

const appNames = ["web-marketing", "web-academy", "web-builder", "web-investor", "web-admin"];

const root = path.resolve(__dirname, "..");

for (const appName of appNames) {
  const appDir = path.join(root, "apps", appName);
  const outDir = path.join(appDir, "out");
  const distDir = path.join(appDir, "dist");

  if (fs.existsSync(outDir)) {
    fs.rmSync(outDir, { recursive: true, force: true });
  }

  if (fs.existsSync(distDir)) {
    fs.rmSync(distDir, { recursive: true, force: true });
  }
}

console.log("Static output cleaned for all web apps.");
