import { onMessage, send } from "../shared/bridge";
import { startPage } from "../shared/l10n";
import { setupPanel } from "./panel";

startPage("panel-title");
const panel = setupPanel(document.getElementById("root")!, send);
onMessage((msg) => panel.receive(msg));
