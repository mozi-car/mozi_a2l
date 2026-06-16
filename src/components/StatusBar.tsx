import "../styles/StatusBar.css";

interface StatusBarProps {
  message?: string;
  type?: "info" | "success" | "error";
}

export default function StatusBar({ message = "Ready", type = "info" }: StatusBarProps) {
  return (
    <footer className={`status-bar status-${type}`}>
      <span className="status-left">mozi.-a2l</span>
      <span className="status-right">{message}</span>
    </footer>
  );
}
