import { useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import "./ControlPanel.css";

type Props = {
  disabled?: boolean;
  onCommandStart: () => void;
  onCommandComplete: () => void;
};

async function runCommand<T>(name: string, onCommandComplete: () => void): Promise<T | undefined> {
  try {
    return await invoke<T>(name);
  } finally {
    onCommandComplete();
  }
}

export function ControlPanel({ disabled, onCommandStart, onCommandComplete }: Props) {
  const handleStartGrid = useCallback(async () => {
    onCommandStart();
    await runCommand("start_grid", onCommandComplete);
  }, [onCommandComplete, onCommandStart]);

  const handleStartRegion = useCallback(async () => {
    onCommandStart();
    await runCommand("start_region", onCommandComplete);
  }, [onCommandComplete, onCommandStart]);

  const handleStopAll = useCallback(async () => {
    onCommandStart();
    await runCommand("stop_all", onCommandComplete);
  }, [onCommandComplete, onCommandStart]);

  return (
    <section className="control-panel">
      <button type="button" onClick={handleStartGrid} disabled={disabled} className="control-panel__button control-panel__button--start">
        Start Grid
      </button>
      <button type="button" onClick={handleStartRegion} disabled={disabled} className="control-panel__button control-panel__button--start">
        Start Region
      </button>
      <button type="button" onClick={handleStopAll} disabled={disabled} className="control-panel__button control-panel__button--stop">
        Stop All
      </button>
    </section>
  );
}
