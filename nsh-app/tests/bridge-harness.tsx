import { host, mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { DesktopBridge, PokettoClient, type PlaytimeUpdatedDto } from "poketto-native";

function errorCode(err: unknown): string {
  if (typeof err === "object" && err !== null && "code" in err) {
    const code = (err as { code?: unknown }).code;
    if (typeof code === "string") {
      return code;
    }
  }
  return "NO_CODE";
}

function assert(condition: boolean, message: string): void {
  if (!condition) {
    throw new Error(message);
  }
}

function BridgeHarness() {
  const dataDir = host.params.dataDir;
  if (typeof dataDir !== "string" || dataDir.trim().length === 0) {
    throw new Error("BridgeHarness requires host.params.dataDir");
  }

  const client = PokettoClient.openAt(dataDir);
  client.setDiscordRpcEnabled(false);

  const output = signal("IDLE");
  const received = signal<PlaytimeUpdatedDto[]>([]);
  const secondFlushed = signal(false);

  let stopEvents: (() => void) | null = null;
  let trackedGameId = "";

  const eventsStatus = () =>
    `EVENTS:${received().length}:${received()[0]?.gameId ?? "none"}:SECOND:${secondFlushed()}`;

  const runCrud = () => {
    const added = client.addLocalGame("/games/Sample/Sample.exe");
    assert(added.title === "Sample", `expected Sample, got ${added.title}`);

    client.updateGame({
      ...added,
      title: "Updated Sample",
      vndbId: "v17",
      isFinished: true,
      wineSettings: {
        useGlobalPrefix: false,
        winePrefix: "/games/pfx",
        wineVersion: "/usr/bin/wine",
        wineType: "protonGE",
        useSteamRuntime: true,
        envVars: { DXVK_HUD: "1", WINEDEBUG: "-all" },
      },
      customPresence: {
        clientId: "999",
        activityType: "playing",
        name: "Poketto",
      },
    });
    client.setGameHidden(added.id, true);

    const games = client.getAllGames();
    assert(games.length === 1, `expected 1 game, got ${games.length}`);
    const saved = games[0];
    assert(saved.title === "Updated Sample", "title mismatch");
    assert(saved.vndbId === "v17", "vndbId mismatch");
    assert(saved.isFinished === true, "isFinished mismatch");
    assert(saved.isHidden === true, "isHidden mismatch");
    assert(saved.wineSettings?.envVars.DXVK_HUD === "1", "DXVK_HUD mismatch");
    assert(saved.wineSettings?.envVars.WINEDEBUG === "-all", "WINEDEBUG mismatch");
    assert(saved.wineSettings?.wineType === "protonGE", "wineType mismatch");
    assert(saved.customPresence?.activityType === "playing", "activityType mismatch");

    client.removeGame(added.id);
    assert(client.getAllGames().length === 0, "expected empty library");
    output.set("CRUD:OK");
  };

  const runSettings = () => {
    client.saveVndbToken("tok-bridge");
    client.setBlurNsfw(true);
    client.setDiscordRpcEnabled(false);
    client.setDiscordRpcButtons(true, false, true);

    let errCode = "NONE";
    try {
      client.setDiscordRpcButtons(true, true, true);
    } catch (err) {
      errCode = errorCode(err);
    }

    const second = PokettoClient.openAt(dataDir);
    const persisted = second.getSettings();
    second.dispose();

    assert(persisted.vndbToken === "tok-bridge", "vndbToken mismatch");
    assert(persisted.blurNsfw === true, "blurNsfw mismatch");
    assert(persisted.discordRpcEnabled === false, "discordRpcEnabled mismatch");
    assert(persisted.discordBtnVndbGame === true, "discordBtnVndbGame mismatch");
    assert(persisted.discordBtnVndbProfile === false, "discordBtnVndbProfile mismatch");
    assert(persisted.discordBtnGithub === true, "discordBtnGithub mismatch");

    client.clearVndbToken();
    assert(client.getSettings().vndbToken === null, "expected cleared token");
    output.set(`SETTINGS:${errCode}:OK`);
  };

  const runEventFirst = () => {
    const game = client.addLocalGame("/usr/bin/true");
    trackedGameId = game.id;
    stopEvents = client.onPlaytimeUpdated((ev) => {
      received.update((items) => [...items, ev]);
    });
    client.launchGame(trackedGameId);
    const flushed = client.flushRunningSessionOnExit();
    output.set(`FLUSH1:${flushed !== null && flushed.gameId === trackedGameId}`);
  };

  const stopAndFlushAgain = () => {
    stopEvents?.();
    stopEvents = null;
    client.launchGame(trackedGameId);
    const second = client.flushRunningSessionOnExit();
    secondFlushed.set(second !== null && second.gameId === trackedGameId);
  };

  const runDesktopValidation = async () => {
    let urlCode = "NONE";
    try {
      await DesktopBridge.openExternalUrl("javascript:alert(1)");
    } catch (err) {
      urlCode = errorCode(err);
    }

    let pathCode = "NONE";
    try {
      await DesktopBridge.openPath("relative/game.exe");
    } catch (err) {
      pathCode = errorCode(err);
    }

    output.set(`DESKTOP_ERR:${urlCode}:${pathCode}`);
  };

  const runPickers = async () => {
    const file = await DesktopBridge.pickFile("Select Game", "Executables", ["exe"], "/games");
    const folder = await DesktopBridge.pickFolder("Select Prefix", "/games");
    output.set(`PICKED:${file ?? "null"}|${folder ?? "null"}`);
  };

  const runAsyncCore = async () => {
    let authCode = "NONE";
    try {
      await client.vndbAuthCheck();
    } catch (err) {
      authCode = errorCode(err);
    }
    const versions = await client.refreshWineVersions();
    output.set(`ASYNC:${authCode}:${Array.isArray(versions)}`);
  };

  return (
    <Window id="main" title="BridgeHarness" defaultSize={{ width: 640, height: 480 }}>
      <View style={{ flex: 1, padding: 12, gap: 6 }}>
        <View testID="run-crud" onPress={runCrud} style={{ padding: 6 }}>
          <Text>Run CRUD</Text>
        </View>
        <View testID="run-settings" onPress={runSettings} style={{ padding: 6 }}>
          <Text>Run Settings</Text>
        </View>
        <View testID="run-event-first" onPress={runEventFirst} style={{ padding: 6 }}>
          <Text>Run Event First</Text>
        </View>
        <View testID="stop-and-flush-again" onPress={stopAndFlushAgain} style={{ padding: 6 }}>
          <Text>Stop And Flush Again</Text>
        </View>
        <View testID="run-desktop-validation" onPress={runDesktopValidation} style={{ padding: 6 }}>
          <Text>Run Desktop Validation</Text>
        </View>
        <View testID="run-pickers" onPress={runPickers} style={{ padding: 6 }}>
          <Text>Run Pickers</Text>
        </View>
        <View testID="run-async-core" onPress={runAsyncCore} style={{ padding: 6 }}>
          <Text>Run Async Core</Text>
        </View>
        <Text testID="output">{output()}</Text>
        <Text testID="events">{eventsStatus()}</Text>
      </View>
    </Window>
  );
}

mount(() => <BridgeHarness />);
