import { host, mount, signal, Text, View } from "nsh";
import { Application, Window } from "nsh/desktop";
import { PokettoClient } from "poketto-native";

function PokettoApp() {
  const paramDataDir =
    typeof host.params.dataDir === "string" && host.params.dataDir.trim().length > 0
      ? host.params.dataDir
      : null;
  const client = paramDataDir
    ? PokettoClient.openAt(paramDataDir)
    : PokettoClient.openDefault();
  client.initApp();
  client.initFileLogger();
  client.startWineScanBackground();

  Application.on("reopen", () => {
    Window.get("main")?.focus();
  });

  Application.on("quit", () => {
    client.flushRunningSessionOnExit();
  });

  const gamesCount = signal(client.getAllGames().length);
  const platform = client.getPlatform();

  return (
    <Window
      id="main"
      title="Poketto"
      defaultSize={{ width: 800, height: 600 }}
      defaultMode="maximized"
      titleBar={{ style: "hidden", controls: "app" }}
    >
      <View
        style={{
          flex: 1,
          backgroundColor: "#FFFFFF",
          alignItems: "center",
          justifyContent: "center",
          gap: 8,
        }}
      >
        <Text style={{ fontSize: 24, color: "#000080" }}>Poketto</Text>
        <Text style={{ fontSize: 14, color: "#475569" }}>
          {`${gamesCount()} games · ${platform}`}
        </Text>
      </View>
    </Window>
  );
}

mount(() => <PokettoApp />);
