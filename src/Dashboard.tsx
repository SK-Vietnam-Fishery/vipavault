import type { AlertLevel, Dashboard } from "./api/types";

export function DashboardView({ data }: { data: Dashboard }) {
  const empty = data.active_services === 0 && data.attention.length === 0;
  return (
    <div className="overview" data-testid="dashboard">
      {empty ? (
        <p data-testid="empty-dashboard">Chưa có dịch vụ trong vault.</p>
      ) : (
        <>
          <div className="stat-grid">
            <article className="card stat">
              <p className="label">Chi phí tháng</p>
              <p className="value">{formatCost(data.monthly_cost)}</p>
            </article>
            <article className="card stat">
              <p className="label">Dịch vụ</p>
              <p className="value">{data.active_services}</p>
            </article>
            <article className="card stat">
              <p className="label">Sắp hết hạn</p>
              <p className="value">
                <span className="alert-red">Đỏ {data.alert_red}</span>
                {" · "}
                <span className="alert-yellow">Vàng {data.alert_yellow}</span>
              </p>
            </article>
          </div>
          <section className="card">
            <h2>Cần xử lý</h2>
            <ul className="plain-list">
              {data.attention.map((row) => (
                <li key={`${row.kind}-${row.label}`}>
                  <span className={alertClass(row.alert)}>{alertText(row.alert)}</span>
                  <span>{row.label}</span>
                  <span className="muted">{kindText(row.kind)}</span>
                  <span className="muted">{row.days_remaining} ngày</span>
                </li>
              ))}
            </ul>
          </section>
          <section className="card">
            <h2>Theo nhà cung cấp</h2>
            <ul className="plain-list">
              {data.providers.map((row) => (
                <li key={row.provider}>
                  <span>{row.provider}</span>
                  <span className="muted">{row.service_count}</span>
                  <span>{formatCost(row.monthly_cost)}</span>
                </li>
              ))}
            </ul>
          </section>
        </>
      )}
      {data.email_count !== null ? (
        <article className="card stat" data-testid="email-count">
          <p className="label">Tài khoản mail</p>
          <p className="value">{data.email_count}</p>
        </article>
      ) : null}
      {data.disks !== null ? (
        <section className="card" data-testid="disk-list">
          <h2>Dung lượng đĩa</h2>
          {data.disks.length === 0 ? (
            <p className="muted">Chưa có số liệu cục bộ.</p>
          ) : (
            <ul className="plain-list">
              {data.disks.map((disk) => (
                <li key={disk.label}>
                  <span>{disk.label}</span>
                  <span className="muted">
                    {disk.used_mb} / {disk.quota_mb} MB
                  </span>
                </li>
              ))}
            </ul>
          )}
        </section>
      ) : null}
    </div>
  );
}

export function alertText(level: AlertLevel): string {
  if (level === "red") {
    return "Đỏ";
  }
  if (level === "yellow") {
    return "Vàng";
  }
  if (level === "green") {
    return "Xanh";
  }
  return "";
}

function alertClass(level: AlertLevel): string {
  if (level === "red") {
    return "alert-red";
  }
  if (level === "yellow") {
    return "alert-yellow";
  }
  if (level === "green") {
    return "alert-green";
  }
  return "muted";
}

function kindText(kind: string): string {
  if (kind === "domain") {
    return "Tên miền";
  }
  if (kind === "ssl") {
    return "Chứng chỉ";
  }
  return "Dịch vụ";
}

function formatCost(value: number): string {
  return `${new Intl.NumberFormat("vi-VN").format(value)} ₫`;
}
