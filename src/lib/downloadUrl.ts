export function splitRawUrls(text: string): string[] {
  return text
    .split(/\s+/)
    .map((part) => part.trim())
    .filter(Boolean);
}

export function normalizeUrls(text: string): string {
  return splitRawUrls(text).join("\n");
}

export function normalizeDownloadUrl(raw: string): string | null {
  const text = raw.trim();
  if (!text.startsWith("http")) return null;

  let url: URL;
  try {
    url = new URL(text);
  } catch {
    return null;
  }

  const host = url.hostname.toLowerCase();
  const isYouTube = host.includes("youtube.com") || host.includes("youtu.be");
  if (!isYouTube) return url.toString();

  if (host.includes("youtu.be")) {
    const videoId = url.pathname.replace("/", "").trim();
    return videoId ? `https://youtu.be/${videoId}` : null;
  }

  if (url.pathname === "/playlist") {
    const list = url.searchParams.get("list");
    return list ? `https://www.youtube.com/playlist?list=${encodeURIComponent(list)}` : null;
  }

  if (url.pathname === "/watch") {
    const videoId = url.searchParams.get("v");
    return videoId ? `https://www.youtube.com/watch?v=${encodeURIComponent(videoId)}` : null;
  }

  return url.toString();
}

export function isPlaylistUrl(url: string): boolean {
  return url.includes("youtube.com/playlist?list=");
}
