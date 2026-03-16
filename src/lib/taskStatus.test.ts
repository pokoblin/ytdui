import { describe, expect, it } from "vitest";
import { getTaskStatusLabel, isFinishedStatus, isRetryableStatus, isRunningStatus } from "@/lib/taskStatus";
import type { TaskStatus } from "@/types/download";

describe("taskStatus", () => {
  it("识别运行中状态", () => {
    expect(isRunningStatus("queued")).toBe(true);
    expect(isRunningStatus("fetching_meta")).toBe(true);
    expect(isRunningStatus("downloading")).toBe(true);
    expect(isRunningStatus("post_processing")).toBe(true);
    expect(isRunningStatus("done")).toBe(false);
    expect(isRunningStatus("failed")).toBe(false);
    expect(isRunningStatus("canceled")).toBe(false);
  });

  it("返回正确的 i18n key 映射", () => {
    const t = ((key: string) => key) as unknown as (key: string) => string;
    const pairs: Array<[TaskStatus, string]> = [
      ["queued", "statusQueued"],
      ["fetching_meta", "statusFetchingMeta"],
      ["downloading", "statusDownloading"],
      ["post_processing", "statusPostProcessing"],
      ["done", "statusDone"],
      ["failed", "statusFailed"],
      ["canceled", "statusCanceled"],
    ];
    for (const [status, expectedKey] of pairs) {
      expect(getTaskStatusLabel(status, t as never)).toBe(expectedKey);
    }
  });

  it("识别完成与可重试状态", () => {
    expect(isFinishedStatus("done")).toBe(true);
    expect(isFinishedStatus("failed")).toBe(true);
    expect(isFinishedStatus("canceled")).toBe(true);
    expect(isFinishedStatus("downloading")).toBe(false);

    expect(isRetryableStatus("failed")).toBe(true);
    expect(isRetryableStatus("canceled")).toBe(true);
    expect(isRetryableStatus("done")).toBe(false);
  });
});
