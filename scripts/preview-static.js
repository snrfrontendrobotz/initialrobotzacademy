#!/usr/bin/env node

const { spawn } = require("child_process");
const path = require("path");

const roots = [
  { app: "web-marketing", port: 4100 },
  { app: "web-academy", port: 4101 },
  { app: "web-builder", port: 4102 },
  { app: "web-investor", port: 4103 },
  { app: "web-admin", port: 4104 }
];

const root = path.resolve(__dirname, "..");
const children = [];

for (const entry of roots) {
  const dir = path.join(root, "apps", entry.app, "dist");
  const child = spawn(
    process.platform === "win32" ? "npx.cmd" : "npx",
    ["serve", "-s", dir, "-l", String(entry.port)],
    { stdio: "inherit" }
  );

  children.push(child);
}

const shutdown = () => {
  for (const child of children) {
    if (!child.killed) {
      child.kill("SIGTERM");
    }
  }
  process.exit(0);
};

process.on("SIGINT", shutdown);
process.on("SIGTERM", shutdown);
