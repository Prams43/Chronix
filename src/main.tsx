import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./index.css";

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
        <div className="deck-stage flex h-dvh w-full flex-col items-center justify-center p-8 text-ink">
          <div className="deck-well w-full max-w-2xl border border-hair-strong p-6">
            <h1 className="text-lg font-semibold text-danger">Interface error occurred</h1>
            <pre className="mt-4 overflow-auto border-t border-hair pt-4 font-mono text-xs text-slate">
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
    <ErrorBoundary>
      <App />
    </ErrorBoundary>
  </React.StrictMode>
);
