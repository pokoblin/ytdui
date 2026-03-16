import { describe, expect, it } from "vitest";
import { isPlaylistUrl, normalizeDownloadUrl, normalizeUrls, splitRawUrls } from "@/lib/downloadUrl";

describe("downloadUrl", () => {
  it("按空白拆分多行 URL", () => {
    expect(splitRawUrls("  a\nb   c\t")).toEqual(["a", "b", "c"]);
    expect(normalizeUrls("  a\nb   c\t")).toBe("a\nb\nc");
  });

  it("忽略非 http 链接", () => {
    expect(normalizeDownloadUrl("youtube.com/watch?v=abc")).toBeNull();
  });

  it("规范化 youtu.be 短链", () => {
    expect(normalizeDownloadUrl("https://youtu.be/abc123?t=10")).toBe("https://youtu.be/abc123");
  });

  it("规范化 youtube watch 与 playlist 链接", () => {
    expect(normalizeDownloadUrl("https://www.youtube.com/watch?v=abc123&list=foo")).toBe(
      "https://www.youtube.com/watch?v=abc123"
    );
    expect(normalizeDownloadUrl("https://www.youtube.com/playlist?list=PL123&index=3")).toBe(
      "https://www.youtube.com/playlist?list=PL123"
    );
  });

  it("保留非 YouTube 链接", () => {
    expect(normalizeDownloadUrl("https://example.com/video?id=1")).toBe("https://example.com/video?id=1");
  });

  it("识别播放列表 URL", () => {
    expect(isPlaylistUrl("https://www.youtube.com/playlist?list=PL123")).toBe(true);
    expect(isPlaylistUrl("https://www.youtube.com/watch?v=abc123")).toBe(false);
  });
});
