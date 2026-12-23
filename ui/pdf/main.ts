import { onMessage, send } from "../shared/bridge";
import { setupPdf } from "./page";

const page = setupPdf(document.getElementById("app")!, send);
onMessage((msg) => page.receive(msg));
send({ type: "pdfReady" });
