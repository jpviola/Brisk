import { onMessage, send } from "../shared/bridge";
import { startPage } from "../shared/l10n";
import { setupPdf } from "./page";

startPage("pdf-title");
const page = setupPdf(document.getElementById("app")!, send);
onMessage((msg) => page.receive(msg));
send({ type: "pdfReady" });
