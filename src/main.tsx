import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { OverlayWindowApp } from "./components/OverlayWindowApp";
import "./index.css";

const isOverlayWindow =
  typeof window !== "undefined" &&
  new URLSearchParams(window.location.search).get("window") === "overlay";

if (isOverlayWindow) {
  document.documentElement.classList.add("overlay-mode");
  document.body.classList.add("overlay-mode");
}

class ErrorBoundary extends React.Component<
  { children: React.ReactNode },
  { error: Error | null }
> {
  constructor(props: { children: React.ReactNode }) {
    super(props);
    this.state = { error: null };
  }

  static getDerivedStateFromError(error: Error) {
    return { error };
  }

  render() {
    if (this.state.error) {
      return (
        <div className="flex h-dvh w-full items-center justify-center bg-paper p-8 text-ink">
          <div className="c-panel w-full max-w-2xl p-6">
            <h1 className="text-lg font-semibold text-danger">Interface error occurred</h1>
            <pre className="mt-4 overflow-auto border-t border-rule pt-4 text-xs text-ink-2">
              {this.state.error.stack || this.state.error.message}
            </pre>
          </div>
        </div>
      );
    }
    return this.props.children;
  }
}

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <ErrorBoundary>{isOverlayWindow ? <OverlayWindowApp /> : <App />}</ErrorBoundary>
  </React.StrictMode>
);
