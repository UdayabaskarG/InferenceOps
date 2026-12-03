import { NavLink, Outlet } from "react-router-dom";

export function Layout({ connected }: { connected: boolean }) {
  return (
    <div className="app-shell">
      <header className="topnav">
        <NavLink to="/" className="brand">
          Inference<span>Ops</span>
        </NavLink>
        <nav className="nav-links">
          <NavLink to="/" end>
            Overview
          </NavLink>
          <NavLink to="/gpus">GPUs</NavLink>
          <NavLink to="/inference">Inference</NavLink>
          <NavLink to="/users">Users & Quotas</NavLink>
          <NavLink to="/alerts">Alerts</NavLink>
        </nav>
        <div className="live-pill">
          <span className={`live-dot ${connected ? "on" : ""}`} />
          {connected ? "Live" : "Reconnecting"}
        </div>
      </header>
      <main>
        <Outlet />
      </main>
    </div>
  );
}
