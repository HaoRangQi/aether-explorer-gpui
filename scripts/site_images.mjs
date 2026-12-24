#!/usr/bin/env node
// 网站截图的槽位校验与替换工具。
// 用法：
//   node scripts/site_images.mjs            校验全部槽位
//   node scripts/site_images.mjs list       列出槽位
//   node scripts/site_images.mjs replace <slot> <source> [--contain]
import { execFileSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  renameSync,
  statSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const siteDirectory = join(root, "site");
const screensDirectory = join(siteDirectory, "assets", "screens");
const manifestPath = join(screensDirectory, "manifest.json");
const pagePath = join(siteDirectory, "index.html");
const slotPattern = /^(hero-\d{2}-[a-z0-9]+(?:-[a-z0-9]+)*|feature-[a-z0-9]+(?:-[a-z0-9]+)*)\.webp$/;

export function readManifest(path = manifestPath) {
  const manifest = JSON.parse(readFileSync(path, "utf8"));
  if (manifest.schemaVersion !== 1) throw new Error("manifest.json: schemaVersion 必须是 1");
  if (!Array.isArray(manifest.slots) || manifest.slots.length === 0) {
    throw new Error("manifest.json: slots 不能为空");
  }
  return manifest;
}

// 只读取 WebP 文件头，足够校验展示尺寸，不依赖图像库。
export function webpSize(buffer) {
  if (buffer.length < 30) throw new Error("文件太短，不是有效的 WebP");
  if (buffer.toString("ascii", 0, 4) !== "RIFF" || buffer.toString("ascii", 8, 12) !== "WEBP") {
    throw new Error("文件不是 RIFF/WEBP");
  }
  const chunk = buffer.toString("ascii", 12, 16);
  if (chunk === "VP8X") {
    return { width: 1 + buffer.readUIntLE(24, 3), height: 1 + buffer.readUIntLE(27, 3) };
  }
  if (chunk === "VP8 ") {
    return {
      width: buffer.readUInt16LE(26) & 0x3fff,
      height: buffer.readUInt16LE(28) & 0x3fff,
    };
  }
  if (chunk === "VP8L") {
    const bits = buffer.readUInt32LE(21);
    return { width: (bits & 0x3fff) + 1, height: ((bits >> 14) & 0x3fff) + 1 };
  }
  throw new Error(`不支持的 WebP 区块：${chunk}`);
}

function imageTags(html) {
  const tags = [];
  for (const match of html.matchAll(/<img\b[^>]*>/g)) {
    const attributes = Object.fromEntries(
      [...match[0].matchAll(/([a-zA-Z_:][-a-zA-Z0-9_:.]*)\s*=\s*"([^"]*)"/g)].map((pair) => [
        pair[1],
        pair[2],
      ]),
    );
    tags.push({
      attributes,
      line: html.slice(0, match.index).split("\n").length,
    });
  }
  return tags;
}

export function validateSiteImages({ manifest = readManifest(), html = readFileSync(pagePath, "utf8") } = {}) {
  const errors = [];
  const slots = new Map();
  const used = new Set();
  let references = 0;

  for (const slot of manifest.slots) {
    if (!slotPattern.test(slot.file)) {
      errors.push(`${slot.file}: 文件名不符合 hero-NN-... / feature-... 规则`);
      continue;
    }
    if (slot.id !== basename(slot.file, ".webp")) {
      errors.push(`${slot.file}: id "${slot.id}" 必须等于去掉扩展名的文件名`);
    }
    if (!Number.isInteger(slot.width) || !Number.isInteger(slot.height) || slot.width < 1 || slot.height < 1) {
      errors.push(`${slot.file}: width/height 必须是正整数`);
      continue;
    }
    if (slots.has(slot.id)) errors.push(`重复的 slot id：${slot.id}`);
    slots.set(slot.id, slot);

    const path = join(screensDirectory, slot.file);
    if (!existsSync(path)) {
      errors.push(`${slot.file}: 文件不存在（${path}）`);
      continue;
    }
    try {
      const actual = webpSize(readFileSync(path));
      if (actual.width !== slot.width || actual.height !== slot.height) {
        errors.push(
          `${slot.file}: 实际 ${actual.width}×${actual.height}，manifest 写的是 ${slot.width}×${slot.height}`,
        );
      }
    } catch (error) {
      errors.push(`${slot.file}: ${error.message}`);
    }
  }

  for (const tag of imageTags(html)) {
    const source = tag.attributes.src ?? "";
    if (!source.startsWith(manifest.directory + "/")) continue;
    references += 1;
    const slotId = tag.attributes["data-slot"];
    if (!slotId) {
      errors.push(`index.html:${tag.line}: ${source} 缺少 data-slot`);
      continue;
    }
    const slot = slots.get(slotId);
    if (!slot) {
      errors.push(`index.html:${tag.line}: data-slot="${slotId}" 没有在 manifest.json 登记`);
      continue;
    }
    if (basename(source) !== slot.file) {
      errors.push(`index.html:${tag.line}: data-slot="${slotId}" 应指向 ${slot.file}，现在是 ${source}`);
    }
    if (String(slot.width) !== tag.attributes.width || String(slot.height) !== tag.attributes.height) {
      errors.push(
        `index.html:${tag.line}: ${slot.file} 的 width/height 应写成 ${slot.width}/${slot.height}`,
      );
    }
    used.add(slotId);
  }

  for (const slot of manifest.slots) {
    if (!used.has(slot.id)) errors.push(`${slot.file}: 已登记但页面没有引用`);
  }

  const knownFiles = new Set(manifest.slots.map((slot) => slot.file));
  for (const name of readdirSync(screensDirectory)) {
    if (!name.endsWith(".webp") || knownFiles.has(name) || name.startsWith(".")) continue;
    errors.push(`${name}: 未登记的 WebP 文件`);
  }

  return { manifest, slots: slots.size, references, errors };
}

function printList(manifest) {
  const rows = manifest.slots.map((slot) => [
    slot.id,
    `${slot.width}×${slot.height}`,
    (slot.where ?? []).join("；"),
  ]);
  const widths = [30, 11, 58];
  console.log(rows.map((row) => row.map((cell, index) => cell.padEnd(widths[index])).join(" ")).join("\n"));
}

function requireTool(name) {
  try {
    execFileSync(name, ["-version"], { stdio: "ignore" });
  } catch {
    throw new Error(`缺少 ${name}。先运行：brew install ffmpeg webp`);
  }
}

function replaceSlot(id, source, { contain = false } = {}) {
  const manifest = readManifest();
  const slot = manifest.slots.find((item) => item.id === id);
  if (!slot) {
    throw new Error(`没有槽位 "${id}"。运行 node scripts/site_images.mjs list 查看全部槽位。`);
  }
  if (!existsSync(source) || !statSync(source).isFile()) {
    throw new Error(`找不到源图片：${source}`);
  }
  requireTool("ffmpeg");
  requireTool("cwebp");

  const target = join(screensDirectory, slot.file);
  const scratch = mkdtempSync(join(tmpdir(), "aether-site-image-"));
  const resized = join(scratch, "resized.png");
  const encoded = join(scratch, "encoded.webp");
  const fit = contain
    ? `scale=${slot.width}:${slot.height}:force_original_aspect_ratio=decrease,pad=${slot.width}:${slot.height}:(ow-iw)/2:(oh-ih)/2:color=0xf2f2f1`
    : `scale=${slot.width}:${slot.height}:force_original_aspect_ratio=increase,crop=${slot.width}:${slot.height}`;

  execFileSync(
    "ffmpeg",
    ["-hide_banner", "-loglevel", "error", "-y", "-i", source, "-vf", fit, "-frames:v", "1", "-f", "image2", resized],
    { stdio: ["ignore", "ignore", "inherit"] },
  );
  execFileSync("cwebp", ["-quiet", "-q", "88", "-m", "6", "-metadata", "none", resized, "-o", encoded]);

  const actual = webpSize(readFileSync(encoded));
  if (actual.width !== slot.width || actual.height !== slot.height) {
    throw new Error(`转换后尺寸 ${actual.width}×${actual.height}，预期 ${slot.width}×${slot.height}`);
  }

  const backupDirectory = join(tmpdir(), `aether-site-image-backup-${Date.now()}-${process.pid}`);
  if (existsSync(target)) {
    mkdirSync(backupDirectory, { recursive: true });
    copyFileSync(target, join(backupDirectory, slot.file));
  }

  const staged = join(screensDirectory, `.${slot.file}.tmp`);
  writeFileSync(staged, readFileSync(encoded));
  renameSync(staged, target);

  console.log(`已替换 ${slot.file} → ${slot.width}×${slot.height}`);
  if (slot.where?.length) console.log(`出现在：${slot.where.join("；")}`);
  if (existsSync(join(backupDirectory, slot.file))) console.log(`旧图备份：${backupDirectory}`);
  console.log("刷新 http://localhost:8765/ 即可看到；再运行 check 确认。");
}

function main() {
  const [command = "check", ...args] = process.argv.slice(2);
  if (command === "check") {
    const report = validateSiteImages();
    if (report.errors.length) {
      console.error(`图片槽位有 ${report.errors.length} 个问题：`);
      for (const error of report.errors) console.error(`- ${error}`);
      process.exit(1);
    }
    console.log(`图片槽位通过：${report.slots} 个文件，${report.references} 处引用。`);
    return;
  }
  if (command === "list") {
    printList(readManifest());
    return;
  }
  if (command === "replace") {
    const [id, source, ...flags] = args;
    if (!id || !source) {
      throw new Error("用法：node scripts/site_images.mjs replace <slot> <source> [--contain]");
    }
    replaceSlot(id, resolve(source), { contain: flags.includes("--contain") });
    const report = validateSiteImages();
    if (report.errors.length) {
      console.error(`替换后校验失败（${report.errors.length} 项），请检查：`);
      for (const error of report.errors) console.error(`- ${error}`);
      process.exit(1);
    }
    console.log(`替换后校验通过：${report.slots} 个文件，${report.references} 处引用。`);
    return;
  }
  throw new Error(`未知命令 "${command}"。可用：check、list、replace`);
}

if (process.argv[1] && pathToFileURL(resolve(process.argv[1])).href === import.meta.url) {
  try {
    main();
  } catch (error) {
    console.error(`错误：${error.message}`);
    process.exit(1);
  }
}
