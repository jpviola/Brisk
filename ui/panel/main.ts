import { onMessage, send } from "../shared/bridge";
import { setupPanel } from "./panel";

const panel = setupPanel(document.getElementById("root")!, send);
onMessage((msg) => panel.receive(msg));
