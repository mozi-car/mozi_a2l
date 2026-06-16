import "../styles/Sidebar.css";

interface SidebarProps {
  activeView: string;
  onViewChange: (view: string) => void;
}

const activities = [
  {
    id: "elf",
    label: "ELF",
    icon: "↗",
    title: "ELF → Base A2L",
    defaultView: "dashboard",
    summary: "解析 ELF、筛选符号、生成 base A2L",
  },
  {
    id: "a2l",
    label: "A2L",
    icon: "▤",
    title: "A2L Operations",
    defaultView: "merge",
    summary: "合并、检查、维护 A2L 文件",
  },
  {
    id: "address",
    label: "Address",
    icon: "⌖",
    title: "Address Update",
    defaultView: "address-update",
    summary: "从 ELF 更新 A2L ECU_ADDRESS",
  },
  {
    id: "header",
    label: "Header",
    icon: "▣",
    title: "Header Builder",
    defaultView: "header-builder",
    summary: "AML + IF_DATA 生成 ASAP header",
  },
  {
    id: "logs",
    label: "Logs",
    icon: "◎",
    title: "Logs",
    defaultView: "logs",
    summary: "查看日志和排查入口",
  },
];

const viewGroups = {
  elf: [
    { id: "dashboard", label: "工作台", icon: "◇", section: "BASE A2L" },
    { id: "elf", label: "ELF 解析", icon: "↗", section: "BASE A2L" },
    { id: "database", label: "符号数据库", icon: "◉", section: "BASE A2L" },
    { id: "a2l", label: "生成 Base A2L", icon: "⚙", section: "BASE A2L" },
  ],
  a2l: [
    { id: "merge", label: "多 A2L 合并", icon: "⇄", section: "A2L TOOLS" },
    { id: "a2l-check", label: "A2L 检查", icon: "✓", section: "A2L TOOLS" },
  ],
  address: [
    { id: "address-update", label: "地址更新", icon: "⌖", section: "ECU ADDRESS" },
  ],
  header: [
    { id: "header-builder", label: "Header 制作", icon: "▣", section: "ASAP HEADER" },
  ],
  logs: [
    { id: "logs", label: "日志与排查", icon: "◎", section: "DIAGNOSTICS" },
  ],
} as const;

export default function Sidebar({ activeView, onViewChange }: SidebarProps) {
  const activeActivity =
    activities.find((activity) =>
      viewGroups[activity.id as keyof typeof viewGroups].some((view) => view.id === activeView)
    ) ?? activities[0];
  const views = viewGroups[activeActivity.id as keyof typeof viewGroups];
  const activeItem = views.find((view) => view.id === activeView) ?? views[0];

  return (
    <aside className="workbench-sidebar">
      <nav className="activity-bar" aria-label="Primary navigation">
        {activities.map((activity) => (
          <button
            key={activity.id}
            type="button"
            className={`activity-dot ${activeActivity.id === activity.id ? "active" : ""}`}
            aria-label={activity.label}
            title={activity.title}
            onClick={() => onViewChange(activity.defaultView)}
          >
            {activity.icon}
          </button>
        ))}
      </nav>

      <nav className="explorer-panel" aria-label="Project views">
        <div className="explorer-title">{activeActivity.title}</div>

        <ul className="view-tree">
          {views.map((view, index) => {
            const showSection = index === 0 || view.section !== views[index - 1].section;
            return (
              <li key={view.id}>
                {showSection && <div className="tree-section">{view.section}</div>}
                <button
                  type="button"
                  className={`tree-item ${activeView === view.id ? "active" : ""}`}
                  onClick={() => onViewChange(view.id)}
                >
                  <span className="tree-icon">{view.icon}</span>
                  <span className="tree-label">{view.label}</span>
                </button>
              </li>
            );
          })}
        </ul>

        <div className="sidebar-summary">
          <span>当前视图</span>
          <strong>{activeItem.label}</strong>
          <small>{activeActivity.summary}</small>
        </div>
      </nav>
    </aside>
  );
}
