import { onMessage, send } from "../shared/bridge";
import { startPage } from "../shared/l10n";
import { setupFamily } from "./family";

startPage("family-title");
const page = setupFamily(document.getElementById("root")!, send);
onMessage((msg) => page.receive(msg));
