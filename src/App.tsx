import { useCallback, useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { ControlPanel } from "./components/ControlPanel";
import "./app.css";

type LauncherEventPayload = {
  level: "info" | "error";
  message: string;
};

export function App() {
  const [logs, setLogs] = useState<string[]>([]);
  const [isBusy, setIsBusy] = useState(false);
  const isTauri = useMemo(() => typeof window !== "undefined" && "__TAURI_INTERNALS__" in window, []);

  useEffect(() => {
    if (!isTauri) {
      setLogs([
        "INFO: Tauri backend not detected.",
        "INFO: Launch the app with `npm run tauri:dev` to stream real OpenSim logs.",
      ]);
      return;
    }

    const unlistenPromise = listen<LauncherEventPayload>("launcher://log", (event) => {
      setLogs((prev) => [...prev, `${event.payload.level.toUpperCase()}: ${event.payload.message}`]);
    });

    return () => {
      unlistenPromise
        .then((unlisten) => unlisten())
        .catch(() => {
          /* ignore */
        });
    };
  }, [isTauri]);

  const handleCommandStart = useCallback(() => setIsBusy(true), []);
  const handleCommandComplete = useCallback(() => setIsBusy(false), []);

  return (
    <div className="app">
      <header className="app__header">
        <h1>Meza Launcher POC</h1>
        <p>Start and stop the OpenSim grid locally. Logs stream in real time below.</p>
      </header>
      {!isTauri && (
        <p className="app__hint">Run `npm run tauri:dev` to enable commands and live logs.</p>
      )}
      <ControlPanel
        onCommandStart={handleCommandStart}
        onCommandComplete={handleCommandComplete}
        disabled={isBusy || !isTauri}
      />
      <section className="app__log-panel">
        <pre>{logs.length === 0 ? "Waiting for output..." : logs.join("\n")}</pre>
      </section>
    </div>
  );
}
