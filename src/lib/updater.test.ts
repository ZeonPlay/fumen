// Linux: Fumen says that a newer version is out and opens its page, it never installs anything.
import { beforeEach, describe, expect, it, vi } from "vitest";

const newerLinuxVersion = vi.fn<() => Promise<string | null>>();
const openUrl = vi.fn(async (_url: string) => {});
const check = vi.fn();
vi.mock("./api", () => ({
  api: { newerLinuxVersion },
  asApiError: (e: unknown) => ({ code: "unknown", message: (e as Error).message }),
  isLinux: true,
  isMac: false,
}));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl }));
vi.mock("@tauri-apps/plugin-updater", () => ({ check }));

describe("updates on Linux", () => {
  let updater: typeof import("./updater");
  beforeEach(async () => {
    vi.resetModules();
    vi.clearAllMocks();
    updater = await import("./updater");
  });

  it("says when a newer version is out, and opens the page for it", async () => {
    newerLinuxVersion.mockResolvedValue("1.7.0");
    await updater.checkForUpdate();
    expect(updater.updateState()).toEqual({ phase: "available", version: "1.7.0" });
    await updater.installUpdate();
    expect(openUrl).toHaveBeenCalledWith("https://fumen.dertesti.dev/linux");
    expect(updater.updateState().phase).toBe("available");
    expect(check).not.toHaveBeenCalled();
  });

  it("is current without one", async () => {
    newerLinuxVersion.mockResolvedValue(null);
    await updater.checkForUpdate();
    expect(updater.updateState().phase).toBe("current");
  });

  it("only mentions a failed look when it was asked for", async () => {
    newerLinuxVersion.mockRejectedValue(new Error("no answer"));
    await updater.checkForUpdate();
    expect(updater.updateState().phase).toBe("idle");
    await updater.checkForUpdate(true);
    expect(updater.updateState()).toEqual({ phase: "error", message: "no answer" });
  });
});
