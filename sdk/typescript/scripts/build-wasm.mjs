import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = new URL("../../../", import.meta.url);
const target = new URL("server/target/", root);
execFileSync("cargo", ["build", "--release", "--locked", "-p", "shigusa-wasm",
  "--target", "wasm32-unknown-unknown", "--target-dir", fileURLToPath(target)],
  { cwd: root, stdio: "inherit" });
const dist = new URL("../dist/", import.meta.url);
mkdirSync(dist, { recursive: true });
copyFileSync(new URL("wasm32-unknown-unknown/release/shigusa_wasm.wasm", target),
             new URL("shigusa.wasm", dist));
