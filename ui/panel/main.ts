import { onMessage, send } from "../shared/bridge";
import { startPage } from "../shared/l10n";
import { mountPanel } from "./panel";

startPage("panel-title");
const panel = mountPanel(document.getElementById("root")!, send);
onMessage((msg) => panel.receive(msg));
