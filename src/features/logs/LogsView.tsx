interface LogsViewProps {
  logPath: string;
  isTaskRunning: boolean;
  elfProgress: number;
  elfProgressMessage: string;
}

export default function LogsView({ logPath, isTaskRunning, elfProgress, elfProgressMessage }: LogsViewProps) {
  return (
    <div className="view-logs">
      <div className="view-header">
        <div>
          <h1>Logs</h1>
          <p>Use logs to diagnose ELF parsing, A2L generation, merge, and future address update failures.</p>
        </div>
      </div>
      <div className="tool-card">
        <h2>Application Log</h2>
        {logPath ? <p className="log-path-info"><code>{logPath}</code></p> : <p>Log path is loading...</p>}
        <div className="import-summary">
          <span>Task running: <strong>{isTaskRunning ? "yes" : "no"}</strong></span>
          <span>Progress: <strong>{elfProgress}%</strong></span>
          <span>Message: <strong>{elfProgressMessage || "-"}</strong></span>
        </div>
      </div>
    </div>
  );
}
