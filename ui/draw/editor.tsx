// The Excalidraw editor for one drawing. Loaded only when a drawing opens (main.tsx), so the
// list and the rest of Brisk never pay for Excalidraw.
import { Excalidraw, MainMenu, WelcomeScreen, exportToBlob, exportToSvg, hashElementsVersion, serializeAsJSON } from "@excalidraw/excalidraw";
import "@excalidraw/excalidraw/index.css";
import type { AppState, BinaryFiles, ExcalidrawImperativeAPI, ExcalidrawInitialDataState } from "@excalidraw/excalidraw/types";
import type { ExcalidrawElement } from "@excalidraw/excalidraw/element/types";
import { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { currentLang, t } from "../shared/l10n";
import type { DrawingInfo } from "../shared/protocol";
import { excalidrawLangCode } from "./lang";

/** Autosave this long after the last change. */
const SAVE_DELAY_MS = 1500;
/** Thumbnail width for the list. */
const THUMB_WIDTH = 320;

type Scene = { elements: readonly ExcalidrawElement[]; appState: AppState; files: BinaryFiles };

async function loadScene(id: number): Promise<ExcalidrawInitialDataState | null> {
  const r = await fetch(`/api/scene?id=${id}`);
  if (!r.ok) return null;
  const data = await r.json();
  return { elements: data.elements ?? [], appState: data.appState ?? {}, files: data.files ?? {}, scrollToContent: true };
}

function liveElements(elements: readonly ExcalidrawElement[]) {
  return elements.filter((e) => !e.isDeleted);
}

/** What a save would change: the drawing's elements and its background. */
function changeKey(s: Scene): string {
  return `${hashElementsVersion(s.elements)}|${s.appState.viewBackgroundColor}|${Object.keys(s.files).length}`;
}

async function postThumb(id: number, s: Scene) {
  const elements = liveElements(s.elements);
  if (elements.length === 0) return;
  const blob = await exportToBlob({
    elements,
    appState: { ...s.appState, exportBackground: true },
    files: s.files,
    mimeType: "image/png",
    getDimensions: (width: number, height: number) => {
      const scale = THUMB_WIDTH / Math.max(width, 1);
      return { width: THUMB_WIDTH, height: Math.max(1, Math.round(height * scale)), scale };
    },
  });
  await fetch(`/api/thumb?id=${id}`, { method: "POST", body: blob });
}

interface EditorProps {
  info: DrawingInfo;
  initial: ExcalidrawInitialDataState | null;
  onBack: () => void;
  /** Set by the editor: saves now if anything changed. */
  flushRef: { current: () => Promise<void> };
}

function Editor({ info, initial, onBack, flushRef }: EditorProps) {
  const api = useRef<ExcalidrawImperativeAPI | null>(null);
  const timer = useRef<number | undefined>(undefined);
  const savedKey = useRef<string | null>(null);
  const saving = useRef<Promise<void>>(Promise.resolve());
  const [status, setStatus] = useState("");
  const dark = window.matchMedia("(prefers-color-scheme: dark)").matches;

  const current = (): Scene | null => {
    const a = api.current;
    return a ? { elements: a.getSceneElementsIncludingDeleted(), appState: a.getAppState(), files: a.getFiles() } : null;
  };

  const save = async () => {
    window.clearTimeout(timer.current);
    const s = current();
    if (!s) return;
    const key = changeKey(s);
    if (key === savedKey.current) return;
    const body = serializeAsJSON(s.elements, s.appState, s.files, "local");
    const r = await fetch(`/api/save?id=${info.id}`, { method: "POST", body }).catch(() => null);
    if (!r?.ok) {
      setStatus(t(r?.status === 413 ? "draw-too-big" : "draw-save-failed"));
      return;
    }
    savedKey.current = key;
    setStatus(t("draw-saved"));
    await postThumb(info.id, s).catch(() => undefined);
  };
  // One save at a time, in order.
  const queueSave = () => (saving.current = saving.current.then(save, save));
  flushRef.current = queueSave;

  useEffect(() => {
    const hidden = () => {
      if (document.visibilityState === "hidden") void queueSave();
    };
    document.addEventListener("visibilitychange", hidden);
    return () => document.removeEventListener("visibilitychange", hidden);
  });

  const onChange = (elements: readonly ExcalidrawElement[], appState: AppState, files: BinaryFiles) => {
    const key = changeKey({ elements, appState, files });
    // The first change is the loaded drawing itself: nothing to save.
    if (savedKey.current === null) {
      savedKey.current = key;
      return;
    }
    if (key === savedKey.current) return;
    setStatus("");
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => void queueSave(), SAVE_DELAY_MS);
  };

  const exportAs = async (format: "png" | "svg") => {
    const s = current();
    if (!s) return;
    const elements = liveElements(s.elements);
    if (elements.length === 0) {
      setStatus(t("draw-empty-export"));
      return;
    }
    const appState = { ...s.appState, exportBackground: true };
    const body =
      format === "png"
        ? await exportToBlob({ elements, appState, files: s.files, mimeType: "image/png" })
        : (await exportToSvg({ elements, appState, files: s.files })).outerHTML;
    const r = await fetch(`/api/export?id=${info.id}&format=${format}`, { method: "POST", body }).catch(() => null);
    if (!r?.ok) {
      setStatus(t("draw-export-failed"));
      return;
    }
    const { fileName } = (await r.json()) as { fileName: string };
    setStatus(t("saved-to-downloads", { fileName }));
  };

  return (
    <div className="editor-shell">
      <Excalidraw
        excalidrawAPI={(a) => (api.current = a)}
        initialData={initial}
        onChange={onChange}
        theme={dark ? "dark" : "light"}
        langCode={excalidrawLangCode(currentLang())}
        name={info.name}
        UIOptions={{
          canvasActions: { loadScene: false, saveToActiveFile: false, export: false, saveAsImage: false },
          tools: { image: true },
        }}
        renderTopRightUI={() => (
          <div className="editor-actions">
            <button type="button" className="tool-btn" onClick={() => void exportAs("png")}>{t("draw-export-png")}</button>
            <button type="button" className="tool-btn" onClick={() => void exportAs("svg")}>{t("draw-export-svg")}</button>
            <button type="button" className="tool-btn back" onClick={onBack}>{t("draw-done")}</button>
          </div>
        )}
      >
        <MainMenu>
          <MainMenu.DefaultItems.ClearCanvas />
          <MainMenu.DefaultItems.ToggleTheme />
          <MainMenu.DefaultItems.ChangeCanvasBackground />
          <MainMenu.DefaultItems.Help />
        </MainMenu>
        <WelcomeScreen>
          <WelcomeScreen.Hints.ToolbarHint />
          <WelcomeScreen.Hints.MenuHint />
          <WelcomeScreen.Center>
            <WelcomeScreen.Center.Heading>{info.name}</WelcomeScreen.Center.Heading>
          </WelcomeScreen.Center>
        </WelcomeScreen>
      </Excalidraw>
      <p className="editor-status" role="status" aria-live="polite">{status}</p>
    </div>
  );
}

/** Mounts the editor for `info` in `root`; `close` saves and unmounts. */
export async function mountEditor(root: HTMLElement, info: DrawingInfo, onBack: () => void) {
  const initial = await loadScene(info.id).catch(() => null);
  const flushRef = { current: async () => {} };
  const reactRoot = createRoot(root);
  reactRoot.render(<Editor info={info} initial={initial} onBack={onBack} flushRef={flushRef} />);
  return {
    async close() {
      await flushRef.current();
      reactRoot.unmount();
    },
  };
}
