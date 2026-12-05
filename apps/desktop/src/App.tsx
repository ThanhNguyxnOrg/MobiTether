import { useEffect, useState } from "react";
import { CommandPalette } from "./components/CommandPalette";
import { IconRail, NAV, StatusBar, Toasts, TopBar } from "./components/Shell";
import { useWorkbench } from "./state/useWorkbench";
import { EnvironmentView } from "./views/EnvironmentView";
import { NetworkView } from "./views/NetworkView";
import { OracleView } from "./views/OracleView";
import { ReproView } from "./views/ReproView";
import { TetherView } from "./views/TetherView";
import { WorkbenchView } from "./views/WorkbenchView";

export function App() {
  const wb = useWorkbench();
  const [paletteOpen, setPaletteOpen] = useState(false);
  const { setView, toggleRecording } = wb;

  // Global keyboard shortcuts: ⌘/Ctrl+K palette, ⌘1–6 views, ⌘⇧R flight recorder.
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const mod = e.metaKey || e.ctrlKey;
      if (!mod) return;
      const key = e.key.toLowerCase();
      if (key === "k") {
        e.preventDefault();
        setPaletteOpen((o) => !o);
      } else if (key === "r" && e.shiftKey) {
        e.preventDefault();
        toggleRecording();
      } else {
        const nav = NAV.find((n) => n.shortcut === e.key);
        if (nav) {
          e.preventDefault();
          setView(nav.id);
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [setView, toggleRecording]);

  return (
    <div className="flex h-dvh overflow-hidden bg-bg text-fg">
      <a className="skip-link" href="#workspace">Skip to workspace</a>
      <IconRail wb={wb} />
      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar wb={wb} onOpenPalette={() => setPaletteOpen(true)} />
        <main id="workspace" tabIndex={-1} className="app-main min-h-0 flex-1 overflow-auto">
          {wb.view === "workbench" && <WorkbenchView wb={wb} />}
          {wb.view === "repro" && <ReproView wb={wb} />}
          {wb.view === "network" && <NetworkView wb={wb} />}
          {wb.view === "oracle" && <OracleView wb={wb} />}
          {wb.view === "environment" && <EnvironmentView wb={wb} />}
          {wb.view === "tether" && <TetherView wb={wb} />}
        </main>
        <StatusBar wb={wb} />
      </div>
      <CommandPalette wb={wb} open={paletteOpen} onClose={() => setPaletteOpen(false)} />
      <Toasts wb={wb} />
    </div>
  );
}
