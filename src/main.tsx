import React from "react";
import ReactDOM from "react-dom/client";

function App() {
  return (
    <main
      data-testid="app"
      style={{
        minHeight: "100vh",
        margin: 0,
        display: "grid",
        placeItems: "center",
        background: "#0b0c0f",
        color: "#eceef2",
        fontFamily: '"Segoe UI Variable Text", "Segoe UI", system-ui, sans-serif',
      }}
    >
      <div style={{ textAlign: "center" }}>
        <h1 style={{ letterSpacing: "-0.03em" }}>Antropic Launcher</h1>
        <p style={{ color: "#969eaa" }}>Task 3 shell</p>
      </div>
    </main>
  );
}

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
