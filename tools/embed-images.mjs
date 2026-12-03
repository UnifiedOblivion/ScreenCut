#!/usr/bin/env node
// Embeds a doc's images: every <img src="relative/path.jpg|png|webp"> becomes a data URI, so the
// doc stays one self-contained file (house report format v8). Paths resolve against the doc.
//   node tools/embed-images.mjs docs/verification.html
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join, extname } from "node:path";

const MIME = { ".jpg": "image/jpeg", ".jpeg": "image/jpeg", ".png": "image/png", ".webp": "image/webp" };
for (const file of process.argv.slice(2)) {
  let n = 0;
  const html = readFileSync(file, "utf8").replace(/(<img\b[^>]*\bsrc=")([^"]+)(")/g, (m, a, src, b) => {
    const type = MIME[extname(src).toLowerCase()];
    if (!type || src.startsWith("data:")) return m;
    n++;
    return a + `data:${type};base64,` + readFileSync(join(dirname(file), src)).toString("base64") + b;
  });
  writeFileSync(file, html);
  console.log(`${file}: embedded ${n} image(s)`);
}
