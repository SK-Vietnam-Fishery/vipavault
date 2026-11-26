import React from "react";
import ReactDOM from "react-dom/client";
import { tauriClient } from "./api/tauriClient";
import { App } from "./App";
import "./styles.css";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App client={tauriClient} />
  </React.StrictMode>
);
