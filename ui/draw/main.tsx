import { onMessage, send } from "../shared/bridge";
import type { DrawingInfo } from "../shared/protocol";
import { setupDrawList } from "./list";

// Excalidraw loads its fonts from brisk://draw/fonts/ (copied there by the build).
(window as unknown as { EXCALIDRAW_ASSET_PATH: string }).EXCALIDRAW_ASSET_PATH = "/";

const listRoot = document.getElementById("list")!;
const editorRoot = document.getElementById("editor")!;
let editor: { close(): Promise<void> } | null = null;
let opening = false;

async function openEditor(info: DrawingInfo) {
  if (editor || opening) return;
  opening = true;
  listRoot.hidden = true;
  editorRoot.hidden = false;
  document.title = info.name;
  const { mountEditor } = await import("./editor");
  editor = await mountEditor(editorRoot, info, () => void closeEditor());
  opening = false;
}

async function closeEditor() {
  const e = editor;
  editor = null;
  await e?.close();
  editorRoot.hidden = true;
  listRoot.hidden = false;
  document.title = "Drawings";
  // Names and thumbnails may have changed.
  send({ type: "drawReady" });
}

const list = setupDrawList(listRoot, send, (info) => void openEditor(info));
onMessage((msg) => list.receive(msg));
send({ type: "drawReady" });
