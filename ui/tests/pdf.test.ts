import { cssToPdf } from "../pdf/editor";
import { setupPdf } from "../pdf/page";
import type { DocInfo, UiMessage } from "../shared/protocol";

const INFO: DocInfo = {
  id: 1,
  name: "worksheet.pdf",
  pages: [
    [612, 792],
    [612, 792],
    [595, 842],
  ],
  rev: 0,
  encryptedInput: false,
};

function pdfPage() {
  const sent: UiMessage[] = [];
  const uploads: { url: string; body: Blob }[] = [];
  const typed: string[] = [];
  const root = document.createElement("div");
  document.body.append(root);
  const p = setupPdf(root, (m) => sent.push(m), {
    upload: async (url, body) => {
      uploads.push({ url, body });
      return { id: 7 };
    },
    typedSignature: async (text) => {
      typed.push(text);
      return { blob: new Blob(["png"], { type: "image/png" }), aspect: 3 };
    },
  });
  const pageItem = (n: number) => root.querySelector<HTMLElement>(`.page[data-page="${n}"]`)!;
  const action = (name: string) => root.querySelector<HTMLButtonElement>(`button[data-action="${name}"]`)!;
  return { root, p, sent, uploads, typed, pageItem, action };
}

const flush = () => new Promise((r) => setTimeout(r, 0));

test("css click maps to pdf points", () => {
  const box = { left: 0, top: 0, width: 306, height: 396 };
  expect(cssToPdf(153, 0, box, [612, 792])).toEqual({ x: 306, y: 792 });
  expect(cssToPdf(0, 396, box, [612, 792])).toEqual({ x: 0, y: 0 });
  expect(cssToPdf(110, 60, { left: 10, top: 10, width: 306, height: 396 }, [612, 792])).toEqual({ x: 200, y: 692 });
});

test("rotate sends PdfApply with selected pages", () => {
  const { p, sent, pageItem, action } = pdfPage();
  p.receive({ type: "pdfOpened", info: INFO });
  pageItem(0).querySelector<HTMLButtonElement>("button.select")!.click();
  pageItem(2).querySelector<HTMLButtonElement>("button.select")!.click();
  expect(pageItem(0).querySelector("button.select")!.getAttribute("aria-pressed")).toBe("true");
  expect(pageItem(1).querySelector("button.select")!.getAttribute("aria-pressed")).toBe("false");
  action("rotate-right").click();
  expect(sent.at(-1)).toEqual({ type: "pdfApply", doc: 1, cmd: { type: "rotate", pages: [0, 2], quarterTurns: 1 } });
  action("delete").click();
  expect(sent.at(-1)).toEqual({ type: "pdfApply", doc: 1, cmd: { type: "delete", pages: [0, 2] } });
});

test("drag reorder sends move", () => {
  const { p, sent, pageItem } = pdfPage();
  p.receive({ type: "pdfOpened", info: INFO });
  pageItem(0).dispatchEvent(new Event("dragstart", { bubbles: true }));
  pageItem(2).dispatchEvent(new Event("dragover", { bubbles: true, cancelable: true }));
  pageItem(2).dispatchEvent(new Event("drop", { bubbles: true, cancelable: true }));
  expect(sent.at(-1)).toEqual({ type: "pdfApply", doc: 1, cmd: { type: "move", from: [0], to: 2 } });
  pageItem(2).dispatchEvent(new Event("dragstart", { bubbles: true }));
  pageItem(0).dispatchEvent(new Event("drop", { bubbles: true, cancelable: true }));
  expect(sent.at(-1)).toEqual({ type: "pdfApply", doc: 1, cmd: { type: "move", from: [2], to: 0 } });
});

test("rev change reloads thumbnails", () => {
  const { root, p } = pdfPage();
  p.receive({ type: "pdfOpened", info: INFO });
  const srcs = () => [...root.querySelectorAll<HTMLImageElement>(".page img")].map((i) => i.getAttribute("src"));
  expect(srcs()).toEqual([0, 1, 2].map((n) => `/api/render?doc=1&page=${n}&width=200&rev=0`));
  p.receive({ type: "pdfChanged", info: { ...INFO, pages: INFO.pages.slice(0, 2), rev: 1 } });
  expect(srcs()).toEqual([0, 1].map((n) => `/api/render?doc=1&page=${n}&width=200&rev=1`));
});

test("password needed shows prompt", () => {
  const { root, p, sent } = pdfPage();
  p.receive({ type: "pdfPasswordNeeded", name: "locked.pdf", retry: false });
  const dialog = root.querySelector<HTMLElement>(".password-dialog")!;
  expect(dialog.hidden).toBe(false);
  expect(dialog.textContent).toContain("locked.pdf");
  expect(dialog.querySelector<HTMLElement>(".password-error")!.hidden).toBe(true);
  const input = dialog.querySelector<HTMLInputElement>("input[type=password]")!;
  input.value = "s3cret";
  dialog.querySelector("form")!.dispatchEvent(new Event("submit", { cancelable: true }));
  expect(sent.at(-1)).toEqual({ type: "pdfPassword", password: "s3cret" });
  expect(dialog.hidden).toBe(true);
  p.receive({ type: "pdfPasswordNeeded", name: "locked.pdf", retry: true });
  expect(dialog.querySelector<HTMLElement>(".password-error")!.hidden).toBe(false);
  expect(input.value).toBe("");
  dialog.querySelector<HTMLButtonElement>("button.cancel")!.click();
  expect(sent.at(-1)).toEqual({ type: "pdfPassword", password: null });
  expect(dialog.hidden).toBe(true);
});

test("typed signature uploads png then sends sign", async () => {
  const { root, p, sent, uploads, typed, pageItem } = pdfPage();
  p.receive({ type: "pdfOpened", info: INFO });
  pageItem(0).querySelector<HTMLButtonElement>("button.edit")!.click();
  const view = root.querySelector<HTMLElement>(".page-view")!;
  view.getBoundingClientRect = () => ({ left: 0, top: 0, width: 306, height: 396, right: 306, bottom: 396, x: 0, y: 0, toJSON: () => ({}) });
  root.querySelector<HTMLButtonElement>('button[data-tool="sign"]')!.click();
  root.querySelector<HTMLButtonElement>('button[data-sign="type"]')!.click();
  root.querySelector<HTMLInputElement>("input.sign-text")!.value = "Ana Ruiz";
  root.querySelector<HTMLButtonElement>("button.sign-use")!.click();
  await flush();
  await flush();
  expect(typed).toEqual(["Ana Ruiz"]);
  expect(uploads.map((u) => u.url)).toEqual(["/api/upload?doc=1&kind=signature"]);
  expect(uploads[0].body.type).toBe("image/png");
  view.dispatchEvent(new MouseEvent("click", { bubbles: true, clientX: 153, clientY: 198 }));
  expect(sent.at(-1)).toEqual({ type: "pdfApply", doc: 1, cmd: { type: "sign", page: 0, x: 231, y: 371, w: 150, h: 50, upload: 7 } });
});

test("error message shown", () => {
  const { root, p } = pdfPage();
  const bar = root.querySelector<HTMLElement>(".error-bar")!;
  expect(bar.hidden).toBe(true);
  p.receive({ type: "pdfError", message: "This PDF is damaged and can't be opened." });
  expect(bar.hidden).toBe(false);
  expect(bar.getAttribute("role")).toBe("alert");
  expect(bar.querySelector(".error-text")!.textContent).toBe("This PDF is damaged and can't be opened.");
  bar.querySelector<HTMLButtonElement>("button.dismiss")!.click();
  expect(bar.hidden).toBe(true);
});

test("start view buttons open files", () => {
  const { sent, action } = pdfPage();
  action("open").click();
  action("merge-new").click();
  action("images").click();
  expect(sent).toEqual([{ type: "pdfOpen" }, { type: "pdfMerge", doc: null }, { type: "pdfOpenImages" }]);
});

test("Alt+arrows move a page the way the arrow points, also right to left", () => {
  const { p, sent, pageItem } = pdfPage();
  p.receive({ type: "pdfOpened", info: INFO });
  const press = (n: number, key: string) => pageItem(n).dispatchEvent(new KeyboardEvent("keydown", { key, altKey: true, bubbles: true }));
  press(0, "ArrowRight");
  expect(sent.at(-1)).toEqual({ type: "pdfApply", doc: 1, cmd: { type: "move", from: [0], to: 1 } });
  document.documentElement.dir = "rtl";
  try {
    // The grid is mirrored: the next page is to the left.
    press(0, "ArrowLeft");
    expect(sent.at(-1)).toEqual({ type: "pdfApply", doc: 1, cmd: { type: "move", from: [0], to: 1 } });
    press(2, "ArrowRight");
    expect(sent.at(-1)).toEqual({ type: "pdfApply", doc: 1, cmd: { type: "move", from: [2], to: 1 } });
  } finally {
    document.documentElement.dir = "";
  }
});
