// src/export/app.ts から型を除いて app.js を作る(開発時だけ使う。Node 22.13 以降)。
import { readFileSync, writeFileSync } from "node:fs";
import { stripTypeScriptTypes } from "node:module";
const source = readFileSync(new URL("../src/export/app.ts", import.meta.url), "utf8");
writeFileSync(new URL("../src/export/app.js", import.meta.url), stripTypeScriptTypes(source, { mode: "strip" }));
