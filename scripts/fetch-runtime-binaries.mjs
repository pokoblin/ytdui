import { createHash } from "node:crypto";
import fs from "node:fs";
import fsp from "node:fs/promises";
import os from "node:os";
import path from "node:path";
import { execFileSync } from "node:child_process";

const ROOT = process.cwd();
const BIN_ROOT = path.join(ROOT, "src-tauri", "bin");

const YTDLP_VERSION = "2026.03.03";
const YTDLP_BASE_URL = `https://github.com/yt-dlp/yt-dlp/releases/download/${YTDLP_VERSION}`;

const FFMPEG_BTBN_TAG = "autobuild-2026-03-12-13-05";
const FFMPEG_BTBN_BASE_URL = `https://github.com/BtbN/FFmpeg-Builds/releases/download/${FFMPEG_BTBN_TAG}`;

const PLATFORM_MAP = {
  "darwin-arm64": {
    binDir: "macos-aarch64",
    ytDlpAsset: "yt-dlp_macos",
    ytDlpSha256: "a87578eb6964540576f9670654712455230daeb83edb3d23f50335879cbfa2e1",
    ffmpeg: {
      type: "direct",
      url: "https://github.com/eugeneware/ffmpeg-static/releases/download/b6.0/ffmpeg-darwin-arm64",
      sha256: "a90e3db6a3fd35f6074b013f948b1aa45b31c6375489d39e572bea3f18336584",
    },
    ytOutName: "yt-dlp",
    ffOutName: "ffmpeg",
  },
  "darwin-x64": {
    binDir: "macos-x86_64",
    ytDlpAsset: "yt-dlp_macos",
    ytDlpSha256: null,
    ffmpeg: {
      type: "direct",
      url: "https://github.com/eugeneware/ffmpeg-static/releases/download/b6.0/ffmpeg-darwin-x64",
      sha256: null,
    },
    ytOutName: "yt-dlp",
    ffOutName: "ffmpeg",
  },
  "linux-x64": {
    binDir: "linux-x86_64",
    ytDlpAsset: "yt-dlp_linux",
    ytDlpSha256: "cc706b94cde1cf92cc155e3632aa290ab5f3809ada8c56c23311335508decdf9",
    ffmpeg: {
      type: "tar.xz",
      url: `${FFMPEG_BTBN_BASE_URL}/ffmpeg-n8.0.1-76-gfa4ee7ab3c-linux64-lgpl-8.0.tar.xz`,
      sha256: "542a24b22e375b04c20968167ae79351f8ca0f8faeee4a89641805acc7aef06f",
      filenameInArchive: "ffmpeg",
    },
    ytOutName: "yt-dlp",
    ffOutName: "ffmpeg",
  },
  "win32-x64": {
    binDir: "windows-x86_64",
    ytDlpAsset: "yt-dlp.exe",
    ytDlpSha256: "554e868ca1df425d4fe90c224980f0862fe20e28dced6256461f16752d7a1218",
    ffmpeg: {
      type: "zip",
      url: `${FFMPEG_BTBN_BASE_URL}/ffmpeg-n8.0.1-76-gfa4ee7ab3c-win64-lgpl-8.0.zip`,
      sha256: "715d945f8b1a39fdfe09a91fc425284e0e9fdd8ff96f036b51f4d1a8a9317191",
      filenameInArchive: "ffmpeg.exe",
    },
    ytOutName: "yt-dlp.exe",
    ffOutName: "ffmpeg.exe",
  },
};

function sha256OfFile(filePath) {
  const hash = createHash("sha256");
  const data = fs.readFileSync(filePath);
  hash.update(data);
  return hash.digest("hex");
}

async function downloadToFile(url, outFile) {
  const response = await fetch(url, { redirect: "follow" });
  if (!response.ok) {
    throw new Error(`download failed (${response.status}) for ${url}`);
  }
  const buffer = Buffer.from(await response.arrayBuffer());
  await fsp.mkdir(path.dirname(outFile), { recursive: true });
  await fsp.writeFile(outFile, buffer);
}

function verifySha256(filePath, expected, label) {
  if (!expected) {
    console.warn(`[warn] ${label} sha256 is not configured, skipped verification.`);
    return;
  }
  const actual = sha256OfFile(filePath);
  if (actual !== expected) {
    throw new Error(`${label} sha256 mismatch: ${actual}`);
  }
}

function findFileRecursively(rootDir, fileName) {
  const stack = [rootDir];
  while (stack.length > 0) {
    const current = stack.pop();
    if (!current) break;
    const entries = fs.readdirSync(current, { withFileTypes: true });
    for (const entry of entries) {
      const full = path.join(current, entry.name);
      if (entry.isDirectory()) {
        stack.push(full);
      } else if (entry.isFile() && entry.name === fileName) {
        return full;
      }
    }
  }
  return null;
}

async function main() {
  const key = `${process.platform}-${process.arch}`;
  const cfg = PLATFORM_MAP[key];
  if (!cfg) {
    throw new Error(`unsupported platform: ${key}`);
  }

  const targetDir = path.join(BIN_ROOT, cfg.binDir);
  await fsp.mkdir(targetDir, { recursive: true });

  const tmpDir = await fsp.mkdtemp(path.join(os.tmpdir(), "ytdui-bin-"));
  try {
    const ytUrl = `${YTDLP_BASE_URL}/${cfg.ytDlpAsset}`;
    const ytTmpFile = path.join(tmpDir, cfg.ytOutName);
    console.log(`[info] downloading yt-dlp: ${ytUrl}`);
    await downloadToFile(ytUrl, ytTmpFile);
    verifySha256(ytTmpFile, cfg.ytDlpSha256, "yt-dlp");
    await fsp.copyFile(ytTmpFile, path.join(targetDir, cfg.ytOutName));

    console.log(`[info] downloading ffmpeg: ${cfg.ffmpeg.url}`);
    if (cfg.ffmpeg.type === "direct") {
      const ffTmpFile = path.join(tmpDir, cfg.ffOutName);
      await downloadToFile(cfg.ffmpeg.url, ffTmpFile);
      verifySha256(ffTmpFile, cfg.ffmpeg.sha256, "ffmpeg");
      await fsp.copyFile(ffTmpFile, path.join(targetDir, cfg.ffOutName));
    } else if (cfg.ffmpeg.type === "tar.xz") {
      const archive = path.join(tmpDir, "ffmpeg.tar.xz");
      const extractDir = path.join(tmpDir, "ffmpeg-extract");
      await downloadToFile(cfg.ffmpeg.url, archive);
      verifySha256(archive, cfg.ffmpeg.sha256, "ffmpeg archive");
      await fsp.mkdir(extractDir, { recursive: true });
      execFileSync("tar", ["-xJf", archive, "-C", extractDir], { stdio: "inherit" });
      const ffmpegPath = findFileRecursively(extractDir, cfg.ffmpeg.filenameInArchive);
      if (!ffmpegPath) {
        throw new Error("ffmpeg binary not found after extraction");
      }
      await fsp.copyFile(ffmpegPath, path.join(targetDir, cfg.ffOutName));
    } else if (cfg.ffmpeg.type === "zip") {
      const archive = path.join(tmpDir, "ffmpeg.zip");
      const extractDir = path.join(tmpDir, "ffmpeg-extract");
      await downloadToFile(cfg.ffmpeg.url, archive);
      verifySha256(archive, cfg.ffmpeg.sha256, "ffmpeg archive");
      await fsp.mkdir(extractDir, { recursive: true });
      execFileSync(
        "powershell",
        ["-NoProfile", "-Command", `Expand-Archive -Path '${archive}' -DestinationPath '${extractDir}' -Force`],
        { stdio: "inherit" }
      );
      const ffmpegPath = findFileRecursively(extractDir, cfg.ffmpeg.filenameInArchive);
      if (!ffmpegPath) {
        throw new Error("ffmpeg.exe not found after extraction");
      }
      await fsp.copyFile(ffmpegPath, path.join(targetDir, cfg.ffOutName));
    } else {
      throw new Error(`unsupported ffmpeg download type: ${cfg.ffmpeg.type}`);
    }

    if (process.platform !== "win32") {
      fs.chmodSync(path.join(targetDir, cfg.ytOutName), 0o755);
      fs.chmodSync(path.join(targetDir, cfg.ffOutName), 0o755);
    }

    const files = fs.readdirSync(targetDir).sort();
    console.log(`[done] binaries installed to ${targetDir}`);
    console.log(`[done] files: ${files.join(", ")}`);
  } finally {
    await fsp.rm(tmpDir, { recursive: true, force: true });
  }
}

main().catch((error) => {
  console.error(`[error] ${error.message}`);
  process.exit(1);
});
