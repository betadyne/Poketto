import { describe, expect, open, test } from "nsh/test";

let dirSeq = 0;

function nextTempDir(label: string): string {
  dirSeq += 1;
  return `/tmp/poketto-nsh-test-${label}-${Date.now()}-${dirSeq}`;
}

describe("nsh-bridge headless integration", () => {
  test("App bootstrap isolates dataDir, handles reopen, and closes cleanly", async () => {
    const dataDir = nextTempDir("bootstrap");
    const app = await open("./App.tsx", {
      platform: "linux",
      width: 800,
      height: 600,
      host: { params: { dataDir } },
    });

    expect(app.windowIds()).toContain("main");
    expect(app.texts()).toContain("Poketto");
    expect(app.texts()).toContain("0 games · linux");

    await app.reopen();
    await app.window("main").pressClose();
  });

  test("library CRUD round-trips camelCase DTOs across TSX and Rust", async () => {
    const dataDir = nextTempDir("crud");
    const app = await open("./tests/bridge-harness.tsx", {
      platform: "linux",
      width: 640,
      height: 480,
      host: { params: { dataDir } },
    });

    await app.press("id:run-crud");
    expect(app.texts()).toContain("CRUD:OK");
  });

  test("settings persist across reopen and reject 3 Discord buttons with Validation code", async () => {
    const dataDir = nextTempDir("settings");
    const app = await open("./tests/bridge-harness.tsx", {
      platform: "linux",
      width: 640,
      height: 480,
      host: { params: { dataDir } },
    });

    await app.press("id:run-settings");
    expect(app.texts()).toContain("SETTINGS:Validation:OK");
  });

  test("onPlaytimeUpdated receives flush events and Stop prevents subsequent deliveries", async () => {
    const dataDir = nextTempDir("events");
    const app = await open("./tests/bridge-harness.tsx", {
      platform: "linux",
      width: 640,
      height: 480,
      host: { params: { dataDir } },
    });

    await app.press("id:run-event-first");
    await app.waitUntil(() => app.texts().some((t) => t.startsWith("EVENTS:1:")));
    expect(app.texts()).toContain("FLUSH1:true");

    await app.press("id:stop-and-flush-again");
    await app.wait(100);

    expect(
      app.texts().some((t) => t.startsWith("EVENTS:1:") && t.endsWith(":SECOND:true")),
    ).toBe(true);
    expect(app.texts().some((t) => t.startsWith("EVENTS:2:"))).toBe(false);
  });

  test("DesktopBridge rejects disallowed URLs and relative paths with Validation code", async () => {
    const dataDir = nextTempDir("desktop-validation");
    const app = await open("./tests/bridge-harness.tsx", {
      platform: "linux",
      width: 640,
      height: 480,
      host: { params: { dataDir } },
    });

    await app.press("id:run-desktop-validation");
    await app.waitUntil(() => app.texts().includes("DESKTOP_ERR:Validation:Validation"));
    expect(app.texts()).toContain("DESKTOP_ERR:Validation:Validation");
  });

  test("DesktopBridge pickFile and pickFolder integrate with nsh/test module stand-ins", async () => {
    const dataDir = nextTempDir("pickers");
    const app = await open("./tests/bridge-harness.tsx", {
      platform: "linux",
      width: 640,
      height: 480,
      host: { params: { dataDir } },
      modules: {
        "poketto-native": {
          "DesktopBridge.pickFile": () => "/games/picked.exe",
          "DesktopBridge.pickFolder": () => "/games/prefixes",
        },
      },
    });

    await app.press("id:run-pickers");
    await app.waitUntil(() => app.texts().includes("PICKED:/games/picked.exe|/games/prefixes"));
    expect(app.texts()).toContain("PICKED:/games/picked.exe|/games/prefixes");
  });

  test("async PokettoClient calls dispatch onto Tokio runtime and preserve AuthRequired code", async () => {
    const dataDir = nextTempDir("async-core");
    const app = await open("./tests/bridge-harness.tsx", {
      platform: "linux",
      width: 640,
      height: 480,
      host: { params: { dataDir } },
    });

    await app.press("id:run-async-core");
    await app.waitUntil(() => app.texts().includes("ASYNC:AuthRequired:true"));
    expect(app.texts()).toContain("ASYNC:AuthRequired:true");
  });
});
