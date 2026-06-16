interface ProgressCardProps {
  message: string;
  percent: number;
}

export default function ProgressCard({ message, percent }: ProgressCardProps) {
  return (
    <div className="progress-card">
      <div className="progress-header">
        <span>{message || "Working..."}</span>
        <strong>{percent}%</strong>
      </div>
      <div className="progress-track">
        <div className="progress-fill" style={{ width: `${percent}%` }} />
      </div>
    </div>
  );
}
